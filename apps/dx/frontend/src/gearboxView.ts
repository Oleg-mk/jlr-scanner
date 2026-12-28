import type {
  GearboxClutch,
  GearboxHint,
  GearboxLesson,
  GearboxMeasured,
  GearboxPoint,
  GearboxReading,
  GearboxScale,
  GearboxSnapshot,
  GearboxValue,
  KeptGearbox,
} from "./contracts.generated";
import { unitWord } from "./liveView";
import { listed } from "./sayings";
import type { SessionState } from "./session";
import { figureOf, howOften, NONE, NOTHING, unbroken, type MarkId, type Moment, type Order, type Todo } from "./trialView";
import { counts, fixed, T, W } from "./words";

/**
 * SDD's check of what the automatic gearbox has learned (ADR-0057), told as the drawing the owner approved tells it («Так,
 * будуємо», 2026-12-28): how far the gearbox's block has had to correct each clutch, whether one of them is at its limit, and,
 * where one has still to learn, what the driver does at this very moment. The core reads, judges and leads; here is how that is
 * said.
 */
export interface Tile {
  title: string;
  words: string;
  figure: string;
  /** While a clutch is taught: whether the number is as the drive asks for. */
  mark: MarkId | null;
}

const UNIT: Record<GearboxMeasured, string> = { TIME: "ms", PRESSURE: "mbar" };
/** A correction: which way of nought it lies is always said. */
const signed = (value: number): string => (value > 0 ? "+" : "") + fixed(value, 0);
const corrected = (measure: GearboxMeasured, value: number): string => unbroken(`${signed(value)} ${unitWord(UNIT[measure])}`);
/** The lever's way there and back is one word: a line never ends inside it. */
const leverOf = (text: string): string => text.replace(/([DNR])–(?=[DNR])/g, "$1\u2060–\u2060");

// ------------------------------------------------------------------ the numbers of this moment

type Figure = "gear" | "revs" | "oil" | "torque";
/** Which of the four a word on what to do is about. */
const ABOUT: Record<GearboxHint, Figure | null> = {
  START_THE_ENGINE: null,
  WARM_THE_OIL: "oil",
  LET_IT_COOL: "oil",
  MOVE_THE_LEVER: null,
  TAKE_THE_GEAR: "gear",
  LEAVE_THE_GEAR: "gear",
  TRY_ANOTHER: "gear",
  GO_UP: "gear",
  LET_IT_ROLL: "gear",
  MORE_REVS: "revs",
  FEWER_REVS: "revs",
  MORE_GAS: "torque",
  LESS_GAS: "torque",
  GOES_WELL: null,
};

export function tilesOf(seen: GearboxSnapshot | null): Tile[] {
  const moment = seen?.moment;
  // Once the check is over its numbers are no longer of now.
  const isNow = seen === null || seen.state === "RUNNING";
  const lesson = isNow ? (seen?.lesson ?? null) : null;
  /** One thing at a time: a cross stands on the number the box beside speaks of, and on no other. */
  const markOf = (which: Figure, fits: boolean | null): MarkId | null => {
    if (lesson === null || fits === null) return null;
    if (fits) return "GOOD";
    return ABOUT[lesson.hint] === which ? "BAD" : null;
  };
  const unknown = isNow ? T("зчитую…") : T("не відповідає");
  const when = isNow ? T("зараз") : T("під час перевірки");
  const tile = (which: Figure, title: string, reading: GearboxReading | undefined, unit: string, words: string, right: string): Tile => {
    const { value, min, max, fits } = reading ?? { value: null, min: null, max: null, fits: null };
    const figure = figureOf(value, unit);
    if (value === null) return { title, words: unknown, figure, mark: null };
    const mark = markOf(which, fits);
    if (mark === null || min === null || max === null) return { title, words, figure, mark: null };
    if (mark === "GOOD") return { title, words: right, figure, mark };
    return { title, words: value < min ? T("від {n}", { n: fixed(min, 0) }) : T("до {n}", { n: fixed(max, 0) }), figure, mark };
  };
  const gear = moment?.gear ?? null;
  const mark = gear === null ? null : markOf("gear", moment?.gearFits ?? null);
  return [
    {
      title: T("Передача"),
      words: gear === null ? unknown : mark === null ? when : mark === "GOOD" ? T("як треба") : T("потрібна {n}", { n: lesson?.gear ?? 0 }),
      figure: gear ?? NONE,
      mark,
    },
    tile("revs", T("Оберти"), moment?.revs, "rpm", !isNow ? when : (moment?.revs.value ?? 0) > 0 ? T("двигун працює") : T("двигун стоїть"), T("як треба")),
    tile("oil", T("Олива коробки"), moment?.oil, "degC", when, T("прогріта")),
    tile("torque", T("Момент"), moment?.torque, "Nm", T("на вході в коробку"), T("як треба")),
  ];
}

// ------------------------------------------------------------------ the clutches

/** One correction of a clutch on its scale, in hundredths of the scale's length. */
export interface Cell {
  tone: "bad" | "young" | "";
  figure: string;
  note: string;
  at: number | null;
}
export interface Row {
  name: string;
  mark: MarkId;
  cells: readonly [time: Cell, pressure: Cell];
}

/** Where on a scale a number stands; one past its end stands at the end. */
const placeOn = ({ from, to }: GearboxScale, value: number): number => (100 * (Math.min(to, Math.max(from, value)) - from)) / (to - from);

/** What is written under a measure's name: its limits and nought between them, or the scale's own ends where it has none. */
export interface Axis {
  name: string;
  hasLimits: boolean;
  zero: number;
  /** The limits' own place on the scale; the whole of it where there are none. */
  zone: readonly [from: number, to: number];
  ticks: ReadonlyArray<readonly [at: number, words: string]>;
}

export function axisOf(measure: GearboxMeasured, scale: GearboxScale | null): Axis {
  const name = `${measure === "TIME" ? T("Час наповнення") : T("Тиск наповнення")}, ${unitWord(UNIT[measure])}`;
  if (scale === null) return { name, hasLimits: true, zero: 0, zone: [0, 0], ticks: [] };
  const [low, high] = [scale.min ?? scale.from, scale.max ?? scale.to];
  return {
    name,
    hasLimits: scale.min !== null && scale.max !== null,
    zero: placeOn(scale, 0),
    zone: [placeOn(scale, low), placeOn(scale, high)],
    ticks: [low, 0, high].map((value) => [placeOn(scale, value), signed(value)] as const),
  };
}

function cellOf({ mark, value, learned }: GearboxValue, scale: GearboxScale | null, { state, learnedFrom }: GearboxSnapshot): Cell {
  const note = (): string => {
    if (mark === "SILENT" || (learned === null && value !== null)) return T("блок не каже");
    if (mark === "WAITING" || learned === null) return state === "RUNNING" ? T("зчитую…") : T("не зчитано");
    return mark === "LEARNING" ? T("навчено {n} з {m}", { n: learned, m: learnedFrom }) : T("навчено {times}", { times: howOften(learned) });
  };
  return {
    tone: mark === "BAD" ? "bad" : mark === "LEARNING" ? "young" : "",
    figure: value === null ? NONE : signed(value),
    note: note(),
    at: value === null || scale === null ? null : placeOn(scale, value),
  };
}

export const rowsOf = (seen: GearboxSnapshot): Row[] =>
  seen.clutches.map((one) => ({
    name: one.name,
    mark: one.mark === "NOT_JUDGED" ? "SILENT" : one.mark,
    cells: [cellOf(one.time, seen.time, seen), cellOf(one.pressure, seen.pressure, seen)],
  }));

// ------------------------------------------------------------------ whose block it is, and its codes

export interface Fact {
  mark: MarkId;
  words: string;
  note: string | null;
}

export function factsOf({ state, carNumber, codes }: GearboxSnapshot): readonly [whose: Fact, held: Fact] {
  const isRunning = state === "RUNNING";
  const whose = (): Fact => {
    if (carNumber === "SAME") return { mark: "GOOD", words: T("Блок коробки від цього авто"), note: T("номер авто в ньому збігається") };
    if (carNumber === "ANOTHER") return { mark: "BAD", words: T("Блок коробки від іншого авто"), note: T("номер авто в ньому інший") };
    return { mark: "WAITING", words: T("Номер авто в блоці коробки"), note: carNumber === "WAITING" && isRunning ? T("зчитую…") : T("порівняти не вдалося") };
  };
  const held = (): Fact => {
    if (codes === null) return { mark: "WAITING", words: T("Коди в блоці коробки"), note: isRunning ? T("зчитую…") : T("блок не каже") };
    if (codes === 0) return { mark: "GOOD", words: T("Кодів несправностей у блоці коробки немає"), note: null };
    return { mark: "BAD", words: T("Кодів у блоці коробки: {n}", { n: codes }), note: null };
  };
  return [whose(), held()];
}

// ------------------------------------------------------------------ what to do at this very moment

const GEARS = [W("першу"), W("другу"), W("третю"), W("четверту"), W("п’яту"), W("шосту"), W("сьому"), W("восьму"), W("дев’яту")];
const gearWord = (gear: number): string => (GEARS[gear - 1] === undefined ? String(gear) : T(GEARS[gear - 1]));

const rangeOf = ({ min, max }: GearboxReading, unit: string | null): string =>
  min === null || max === null ? "" : T("треба від {a} до {b}", { a: fixed(min, 0), b: unit === null ? fixed(max, 0) : figureOf(max, unit) });

function momentOf({ hint, gear, downTo, slowIn }: GearboxLesson, { revs, oil, torque }: GearboxSnapshot["moment"]): Moment {
  const next = (title: string, text: string): Moment => ({ mark: "NEXT", title, text });
  const wrong = (title: string, text: string): Moment => ({ mark: "BAD", title, text });
  const its = gearWord(gear);
  switch (hint) {
    case "START_THE_ENGINE":
      return next(T("Заведіть двигун"), T("коробка вчиться лише на ходу"));
    case "WARM_THE_OIL":
      return wrong(T("Прогрійте коробку"), rangeOf(oil, "degC"));
    case "LET_IT_COOL":
      return wrong(T("Хай охолоне"), rangeOf(oil, "degC"));
    case "MOVE_THE_LEVER":
      return next(T("Поводіть важелем"), leverOf(T("гальмо натиснуте: N–D–N і N–R–N, по п’ять разів")));
    case "TAKE_THE_GEAR":
      return next(T("Увімкніть {gear}", { gear: its }), T("і тримайте її"));
    case "LEAVE_THE_GEAR":
      return next(T("Тепер {gear}", { gear: gearWord(gear + 1) }), T("тоді знову {gear}", { gear: its }));
    case "TRY_ANOTHER":
      return slowIn === null
        ? next(T("Змініть передачу"), T("і поверніться на {gear}", { gear: its }))
        : next(T("Спробуйте {gear}", { gear: its }), T("навчання затягнулося"));
    case "GO_UP":
      return next(T("Розганяйтеся"), T("плавно, доки не ввімкне {gear}", { gear: its }));
    case "LET_IT_ROLL":
      return next(T("Відпустіть газ"), T("без гальма, доки не ввімкне {gear}", { gear: gearWord(downTo ?? gear) }));
    case "MORE_REVS":
      return wrong(T("Додайте обертів"), rangeOf(revs, null));
    case "FEWER_REVS":
      return wrong(T("Зменшіть оберти"), rangeOf(revs, null));
    case "MORE_GAS":
      return wrong(T("Додайте газу"), rangeOf(torque, "Nm"));
    case "LESS_GAS":
      return wrong(T("Менше газу"), rangeOf(torque, "Nm"));
    case "GOES_WELL":
      return { mark: "GOOD", title: T("Так тримати"), text: T("коробка вчиться") };
  }
}

/** The drive that teaches, as the driver is told of it before they set off; `young` are all that have still to learn. */
function driveOf({ clutches, way, gear, downTo, speedFrom, speedTo }: GearboxLesson, young: readonly string[]): Todo {
  const its = gearWord(gear);
  const isOne = clutches.length === 1;
  const steps = [T("Їдьте вдвох: ноутбук у пасажира.")];
  if (way === "UP_AND_DOWN") {
    steps.push(T("У режимі D плавно розженіться, доки коробка не ввімкне {gear}.", { gear: its }));
    steps.push(
      downTo === null
        ? T("Зупиніться й почніть знову.")
        : T("Відпустіть газ і котіться без гальма, доки не ввімкне {gear}. І так знову.", { gear: gearWord(downTo) }),
    );
  } else if (way === "HOLD_AND_LEAVE") {
    steps.push(T("Увімкніть режим S і {gear} передачу.", { gear: its }));
    steps.push(T("Щойно навчиться ще раз, увімкніть {gear} і поверніться.", { gear: gearWord(gear + 1) }));
  } else {
    const how = speedFrom === null || speedTo === null ? T("з легким газом") : unbroken(`${fixed(speedFrom, 0)}–${figureOf(speedTo, "kph")}`);
    steps.push(T("Увімкніть режим S і тримайте {gear} передачу.", { gear: its }));
    steps.push(isOne ? T("Їдьте рівно, {how}, доки не навчиться.", { how }) : T("Їдьте рівно, {how}, доки не навчаться.", { how }));
  }
  const isPart = young.some((name) => !clutches.includes(name));
  const title = isPart ? T("Спершу навчіть {list}", { list: listed([...clutches].sort()) }) : isOne ? T("Навчіть його в дорозі") : T("Навчіть їх у дорозі");
  return { title, text: null, steps, page: null };
}

// ------------------------------------------------------------------ what came of it

const isYoung = ({ time, pressure }: GearboxClutch): boolean => time.mark === "LEARNING" || pressure.mark === "LEARNING";
const youngOf = (clutches: readonly GearboxClutch[]): string[] => clutches.filter(isYoung).map((one) => one.name);
const namesOf = (points: readonly GearboxPoint[]): string[] => [...new Set(points.map((one) => one.clutch))].sort();

/** «Фрикціон E», of one of them, or of several by their letters. */
function headOf(names: readonly string[], all: number, words: readonly [one: string, several: string, every: string]): string {
  const [one, several, every] = words;
  if (names.length === 1) return T(one, { x: names[0] });
  return names.length === all ? T(every) : T(several, { list: listed(names) });
}
const LEARNS = [W("Фрикціон {x} ще вчиться"), W("Фрикціони {list} ще вчаться"), W("Усі фрикціони ще вчаться")] as const;
const IS_PAST = [W("Фрикціон {x} за межею"), W("Фрикціони {list} за межею"), W("Усі фрикціони за межею")] as const;

/** The one farthest past its limit, and what a number so high comes of. */
function pastOf(outside: readonly GearboxPoint[]): string {
  const [first, ...more] = [...outside].sort((a, b) => b.value / b.limit - a.value / a.limit);
  const fill = { x: first.clutch, value: corrected(first.measure, first.value), limit: signed(first.limit) };
  const said =
    more.length > 0
      ? T("Найдалі фрикціон {x}: {value}, норма до {limit}.", fill)
      : first.measure === "TIME"
        ? T("Час наповнення {value}, норма до {limit}.", fill)
        : T("Тиск наповнення {value}, норма до {limit}.", fill);
  return first.measure === "TIME" && first.value > 0 ? `${said} ${T("Так буває від зносу або втрати тиску оливи.")}` : said;
}

function goodText({ clutches, pressure, nearest }: GearboxSnapshot): string {
  const n = clutches.length;
  const said =
    pressure?.min == null
      ? T("Час наповнення всіх {n} фрикціонів у межах норми.", { n })
      : T("Усі {n} {word} у межах норми.", { n, word: counts(n, "фрикціон", "фрикціони", "фрикціонів") });
  if (nearest === null) return said;
  return `${said} ${T("Найближче до межі фрикціон {x}: {value}, норма до {limit}.", { x: nearest.clutch, value: corrected(nearest.measure, nearest.value), limit: signed(nearest.limit) })}`;
}

/** What the page's quarter says beside the clutches; `isKept` where the check stays in the car's history. */
export function orderOf(check: SessionState["gearbox"], isKept: boolean): Order {
  const result = (more: Partial<Order>): Order => ({ ...NOTHING, head: T("Підсумок"), ...more });
  const again = T("Перевірте кабель і запалювання, тоді повторіть.");
  const reading = result({ text: T("Зчитую, чого навчився кожен фрикціон.") });
  if (check === null) return reading;
  if (check === "failed" || check.error !== null || (check.verdict === null && check.state !== "RUNNING")) {
    return result({ big: T("Перевірка не почалася"), text: again });
  }
  const { finding, verdict, clutches, lesson, moment, outside, codes, leverAfter } = check;
  const isRunning = check.state === "RUNNING";
  if (finding === null) {
    if (isRunning) return clutches.every((one) => one.time.value !== null) ? result({ text: T("Навчено. Зчитую числа ще раз.") }) : reading;
    if (verdict === "NO_ANSWER") return result({ big: T("Блок коробки не відповідає"), text: again });
    return result({ big: T("Перевірку зупинено"), text: T("Натисніть «Повторити», щоб почати її знову.") });
  }
  const foot =
    [
      verdict === "NO_ANSWER" ? T("Блок коробки перестав відповідати: це останні числа.") : "",
      !isRunning && isKept && finding !== "NOT_TOLD" ? T("Підсумок збережено в історії сесій.") : "",
    ]
      .filter((one) => one !== "")
      .join(" ") || null;
  if (finding === "ANOTHER_CAR") {
    return result({
      big: T("Блок коробки від іншого авто"),
      text: T("У ньому записано номер іншого авто, тож його числа можуть бути не про цю коробку."),
      todo: [{ title: T("Що робити"), text: T("Хай спеціаліст налаштує його під це авто, тоді повторіть перевірку."), steps: [], page: null }],
      foot,
    });
  }
  if (finding === "NOT_TOLD") {
    return result({ big: T("Блок сказав не все"), text: T("Про частину фрикціонів чисел немає, тож підсумку не буде. Повторіть перевірку."), foot });
  }
  if (finding === "LEARNING") {
    const names = youngOf(clutches);
    return result({
      big: headOf(names, clutches.length, LEARNS),
      text: T("Вірити числам рано: кожен має навчитися щонайменше {times}.", { times: howOften(check.learnedFrom) }),
      now: lesson === null ? null : momentOf(lesson, moment),
      todo: lesson === null ? [{ title: null, text: T("Щоб навчити, натисніть «Повторити» і їдьте вдвох."), steps: [], page: null }] : [driveOf(lesson, names)],
      foot,
    });
  }
  const held = codes !== null && codes > 0;
  if (finding === "OUTSIDE") {
    const steps = held
      ? [T("Спершу розберіться з кодами в блоці коробки."), T("Скиньте навчені значення й навчіть коробку знову."), T("Знову за межею? Збережіть звіт і покажіть коробку спеціалісту.")]
      : [T("Збережіть звіт для спеціаліста."), T("Скиньте навчені значення й навчіть коробку знову."), T("Знову за межею? Покажіть коробку спеціалісту.")];
    return result({
      big: headOf(namesOf(outside), clutches.length, IS_PAST),
      text: pastOf(outside),
      todo: [{ title: T("Що робити"), text: null, steps, page: held ? "faults" : "tests", hasReport: !held }],
      foot,
    });
  }
  const todo: Todo[] = [];
  if (leverAfter) todo.push({ title: T("Насамкінець"), text: leverOf(T("На місці, з натиснутим гальмом, поводіть важелем: N–D–N і N–R–N, по п’ять разів.")), steps: [], page: null });
  todo.push(
    held
      ? { title: T("У блоці коробки є коди"), text: T("Числа про них не кажуть. Спершу розберіться з кодами."), steps: [], page: "faults" }
      : {
          title: T("Коробка все одно смикає?"),
          text: T("Ці числа причини не показують. Подивіться коди інших блоків і покажіть коробку спеціалісту."),
          steps: [],
          page: "faults",
        },
  );
  return result({ big: T("Коробка в нормі"), text: goodText(check), todo, foot });
}

// ------------------------------------------------------------------ what the history and the report say of it

/** What the check found, in a line. */
export function endOfGearbox(kept: KeptGearbox | null): string | null {
  if (kept === null || kept.finding === "NOT_TOLD") return null;
  if (kept.finding === "ANOTHER_CAR") return T("блок коробки від іншого авто");
  if (kept.finding === "GOOD") return T("фрикціони в нормі");
  if (kept.finding === "LEARNING") {
    const young = youngOf(kept.clutches);
    return young.length === 1 ? T("ще вчиться фрикціон {x}", { x: young[0] }) : T("ще вчаться фрикціони {list}", { list: listed(young) });
  }
  // A clutch may be past the limit in its time and in its pressure: both are said behind its letter.
  const past = [...new Set(kept.outside.map((one) => one.clutch))].map((name) => {
    const points = kept.outside.filter((one) => one.clutch === name);
    return `${name} (${points.map((one) => T("{value}, норма до {limit}", { value: corrected(one.measure, one.value), limit: signed(one.limit) })).join("; ")})`;
  });
  return past.length === 1 ? T("за межею фрикціон {x}", { x: past[0] }) : T("за межею фрикціони {list}", { list: listed(past) });
}

/** The numbers of every clutch, a row for each, for the one who is to judge of the gearbox by the report. */
export function figuresOf(kept: KeptGearbox | null): ReadonlyArray<readonly [name: string, time: string, pressure: string]> {
  const said = (measure: GearboxMeasured, { value, learned }: GearboxValue): string => {
    if (value === null) return NONE;
    const figure = corrected(measure, value);
    return learned === null ? figure : `${figure} · ${T("навчено {times}", { times: howOften(learned) })}`;
  };
  if (kept === null || kept.finding === "NOT_TOLD") return [];
  return kept.clutches.map((one) => [one.name, said("TIME", one.time), said("PRESSURE", one.pressure)] as const);
}
