import type { GearsHint, GearsNow, GearsPlace, GearsSnapshot, KeptGears } from "./contracts.generated";
import { gearWord, rangeOf } from "./gearboxView";
import { listed } from "./sayings";
import type { SessionState } from "./session";
import type { Figures } from "./sessionsView";
import { markOf, NONE, NOTHING, numberTile, secondsWord, type Fact, type MarkId, type Moment, type Order, type Tile, type Todo } from "./trialView";
import { counts, fixed, raised, T, W } from "./words";

/**
 * SDD's check of whether every gear engages and holds (ADR-0057, amended on 2026-12-30), told as the drawing the owner approved
 * tells it («Так, будуємо»): the places of the lever on the spot and the lower gears on the road, each to stay in for ten
 * seconds. SDD says at its end that the gearbox is well or that not everything was met; here it is said which gear the block
 * asked for in vain, what stayed in, and which clutch engages it. The core reads, judges and leads; here is how that is said.
 */

/** A place of the lever, or a gear: its name, and what is said of a gearbox that stays in it. */
const PLACES: Record<string, readonly [is: string, stays: string]> = {
  P: [W("паркування"), W("на паркуванні")],
  N: [W("нейтраль"), W("на нейтралі")],
  R: [W("задній хід"), W("на задньому ході")],
  "1": [W("перша"), W("на першій")],
  "2": [W("друга"), W("на другій")],
  "3": [W("третя"), W("на третій")],
  "4": [W("четверта"), W("на четвертій")],
  "5": [W("п’ята"), W("на п’ятій")],
};
const isGear = (name: string | null): boolean => name !== null && /^\d+$/.test(name);
const wordOf = (name: string): string => (PLACES[name] === undefined ? T("передача {n}", { n: name }) : T(PLACES[name][0]));
const staysIn = (name: string | null): string =>
  name === null ? T("без передачі") : PLACES[name] === undefined ? T("на передачі {n}", { n: name }) : T(PLACES[name][1]);
/** As it is told to be engaged: a gear by its word, a place of the lever by the letter that stands on it. */
const taken = (name: string): string => (isGear(name) ? gearWord(Number(name)) : name);
/** Where the sentence says «його» of it, and not «її». */
const isHe = (name: string): boolean => name === "P" || name === "R";

const isHeld = ({ mark }: GearsPlace): boolean => mark === "HELD";
const isFailed = ({ mark }: GearsPlace): boolean => mark === "FAILS";
const failsWords = (failed: readonly GearsPlace[]): string =>
  failed.length === 1 ? T("{gear} не вмикається", { gear: wordOf(failed[0].name) }) : T("{list} не вмикаються", { list: listed(failed.map((one) => wordOf(one.name))) });

// ------------------------------------------------------------------ the numbers of this moment

type Figure = "gear" | "revs" | "oil" | "sport";
/** Which of the four a word on what to do is about. */
const ABOUT: Record<GearsHint, Figure | null> = {
  START_THE_ENGINE: null,
  WARM_THE_OIL: "oil",
  LET_IT_COOL: "oil",
  SELECT: "gear",
  HOLD: null,
  DOES_NOT_ENGAGE: "gear",
  CHOOSE_SPORT: "sport",
  MORE_REVS: "revs",
  FEWER_REVS: "revs",
};

export function tilesOfGears(seen: GearsSnapshot | null): Tile[] {
  const { engaged = null, revs = null, oil = null, sport = null } = seen?.moment ?? {};
  const isNow = seen === null || seen.state === "RUNNING";
  const now = seen?.now ?? null;
  const mark = (which: Figure, fits: boolean | null): MarkId | null => (now === null ? null : markOf(fits, ABOUT[now.hint] === which));
  const unknown = isNow ? T("зчитую…") : T("не відповідає");
  const when = isNow ? T("зараз") : T("під час перевірки");
  const gear = mark("gear", now === null || engaged === null ? null : engaged === now.gear);
  const isDriven = now?.onTheRoad === true;
  const mode = isDriven ? mark("sport", sport) : null;
  return [
    {
      title: T("Передача"),
      words: engaged === null ? unknown : gear === null ? when : gear === "GOOD" ? T("як треба") : T("потрібна {n}", { n: now?.gear ?? NONE }),
      figure: engaged ?? NONE,
      mark: gear,
    },
    numberTile(T("Оберти"), revs, "rpm", mark("revs", revs?.fits ?? null), {
      words: !isNow ? when : (revs?.value ?? 0) > 0 ? T("двигун працює") : T("двигун стоїть"),
      right: T("як треба"),
      unknown,
    }),
    numberTile(T("Олива коробки"), oil, "degC", mark("oil", oil?.fits ?? null), { words: when, right: T("прогріта"), unknown }),
    {
      title: T("Режим S"),
      words: sport === null ? unknown : !isNow ? when : mode === "GOOD" ? T("як треба") : mode === "BAD" ? T("потрібен зараз") : T("потрібен у дорозі"),
      figure: sport === null ? NONE : sport ? T("увімкнено") : T("вимкнено"),
      isWord: sport !== null,
      mark: mode,
    },
  ];
}

// ------------------------------------------------------------------ the gear that is in, and all of them

/** What is in, what the block asks its clutches for, and for how many seconds of those it is to it has stayed in. */
export interface Dial {
  engaged: string;
  asked: string | null;
  seconds: number;
  of: number;
  /** The gear asked for does not engage: for longer than a shift takes another one stays in. */
  isOff: boolean;
}
export function dialOf({ moment, gears, heldFor }: GearsSnapshot): Dial {
  const { engaged, asked } = moment;
  const its = gears.find((one) => one.name === asked);
  const isIn = engaged !== null && engaged === asked;
  return { engaged: engaged ?? NONE, asked, seconds: isIn ? (its?.seconds ?? 0) : 0, of: heldFor, isOff: !isIn && its !== undefined && isFailed(its) };
}

export interface Row {
  name: string;
  words: string;
  clutches: readonly string[];
  /** How it has done so far, in a word. */
  state: string;
  isNow: boolean;
  tone: "done" | "bad" | "";
  mark: MarkId;
}
export interface Group {
  title: string;
  note: string;
  rows: Row[];
}

export function groupsOf({ gears, now, heldFor, state }: GearsSnapshot): Group[] {
  const row = (one: GearsPlace): Row => {
    const isNow = now?.gear === one.name;
    const said = { name: one.name, words: wordOf(one.name), clutches: one.clutches, isNow };
    if (isHeld(one)) return { ...said, state: secondsWord(heldFor), tone: "done", mark: "GOOD" };
    if (isFailed(one)) return { ...said, state: T("не вмикається"), tone: "bad", mark: "BAD" };
    if (isNow) return { ...said, state: T("{n} з {m}", { n: one.seconds, m: heldFor }), tone: "", mark: "NEXT" };
    return { ...said, state: state === "RUNNING" ? T("попереду") : T("не перевірено"), tone: "", mark: "WAITING" };
  };
  const group = (title: string, note: string, onTheRoad: boolean): Group => ({ title, note, rows: gears.filter((one) => one.onTheRoad === onTheRoad).map(row) });
  return [group(T("На місці"), T("гальмо натиснуте"), false), group(T("У дорозі"), T("режим S"), true)].filter(({ rows }) => rows.length > 0);
}

/** So many codes are named under a page's numbers; the page of the faults has them all. */
const NAMED = 3;
export function factsOfGears({ state, gearboxCodes, engineCodes }: GearsSnapshot): readonly Fact[] {
  const fact = (codes: readonly string[] | null, untold: string, none: string, some: string): Fact => {
    if (codes === null) return { mark: "WAITING", words: untold, note: state === "RUNNING" ? T("зчитую…") : T("блок не каже") };
    if (codes.length === 0) return { mark: "GOOD", words: none, note: null };
    const list = codes.slice(0, NAMED).join(", ");
    return { mark: "BAD", words: some, note: codes.length > NAMED ? T("{list} і ще {n}", { list, n: codes.length - NAMED }) : list };
  };
  return [
    fact(gearboxCodes, T("Коди в блоці коробки"), T("Кодів у блоці коробки немає"), T("Кодів у блоці коробки: {n}", { n: gearboxCodes?.length ?? 0 })),
    fact(engineCodes, T("Коди в блоці двигуна"), T("Кодів у блоці двигуна немає"), T("Кодів у блоці двигуна: {n}", { n: engineCodes?.length ?? 0 })),
  ];
}

// ------------------------------------------------------------------ what to do at this very moment

function momentOf({ hint, gear, onTheRoad, seconds }: GearsNow, { moment }: GearsSnapshot): Moment {
  const next = (title: string, text: string): Moment => ({ mark: "NEXT", title, text });
  const wrong = (title: string, text: string): Moment => ({ mark: "BAD", title, text });
  const time = secondsWord(seconds ?? 0);
  switch (hint) {
    case "START_THE_ENGINE":
      return next(T("Заведіть двигун"), T("інакше не перевірити"));
    case "WARM_THE_OIL":
      return wrong(T("Прогрійте коробку"), rangeOf(moment.oil, "degC"));
    case "LET_IT_COOL":
      return wrong(T("Хай охолоне"), rangeOf(moment.oil, "degC"));
    case "SELECT":
      if (!onTheRoad) return next(T("Увімкніть {x}", { x: gear }), T("гальмо натиснуте"));
      return isGear(moment.engaged) || isGear(moment.asked)
        ? next(T("Увімкніть {gear}", { gear: taken(gear) }), T("і тримайте її"))
        : next(T("Рушайте"), T("і ввімкніть {gear}", { gear: taken(gear) }));
    case "HOLD":
      return next(T("Тримайте {gear}", { gear: taken(gear) }), T("ще {time}", { time }));
    case "DOES_NOT_ENGAGE":
      return wrong(raised(T("{gear} не вмикається", { gear: wordOf(gear) })), T("уже {time}", { time }));
    case "CHOOSE_SPORT":
      return wrong(T("Увімкніть режим S"), T("секунди стоять"));
    case "MORE_REVS":
      return wrong(T("Додайте обертів"), rangeOf(moment.revs, null));
    case "FEWER_REVS":
      return wrong(T("Зменшіть оберти"), rangeOf(moment.revs, null));
  }
}

/** The part of the way the person is on, as they are told of it once; and what comes after it. */
function wayOf({ onTheRoad }: GearsNow, { gears, moment }: GearsSnapshot): Todo[] {
  const names = (road: boolean): string[] => gears.filter((one) => one.onTheRoad === road).map((one) => one.name);
  const driven = names(true);
  const part = (title: string, steps: string[]): Todo => ({ title, text: null, steps, page: null });
  if (onTheRoad) {
    const { min, max } = moment.revs;
    return [
      part(T("У дорозі"), [
        T("Їдьте вдвох: ноутбук у пасажира."),
        T("Увімкніть режим S."),
        T("Передачі від {a} до {b} вмикайте пелюстками.", { a: driven[0], b: driven[driven.length - 1] }),
        ...(min === null || max === null ? [] : [T("Оберти: {a}–{b}.", { a: fixed(min, 0), b: fixed(max, 0) })]),
      ]),
    ];
  }
  const left = gears.filter((one) => one.onTheRoad && !isHeld(one) && !isFailed(one)).length;
  return [
    part(T("На місці"), [
      T("Двигун працює, гальмо натиснуте."),
      T("Вмикайте {list} по черзі.", { list: listed(names(false)) }),
      ...(left === 0 ? [] : [T("Далі {n} {word} у дорозі, удвох.", { n: left, word: counts(left, "передача", "передачі", "передач") })]),
    ]),
  ];
}

// ------------------------------------------------------------------ what came of it

/** How long the block asked for it in vain, what stayed in, and which clutch engages it; of several, the one they share. */
function failedText(failed: readonly GearsPlace[]): string {
  const [one, ...more] = failed;
  const where = staysIn(one.stayed);
  if (more.length > 0) {
    const shared = one.clutches.filter((name) => more.every(({ clutches }) => clutches.includes(name)));
    const said = more.every(({ stayed }) => stayed === one.stayed) ? T("Блок просив кожну, коробка лишалася {where}.", { where }) : T("Блок просив кожну, та коробка їх не вмикала.");
    return shared.length === 1 ? `${said} ${T("Спільний для них фрикціон {x}.", { x: shared[0] })}` : said;
  }
  const fill = { time: secondsWord(one.inVain ?? 0), where };
  const said = isHe(one.name) ? T("Блок просив його {time}, коробка лишалася {where}.", fill) : T("Блок просив її {time}, коробка лишалася {where}.", fill);
  const { clutches } = one;
  if (clutches.length === 0) return said;
  return `${said} ${clutches.length === 1 ? T("Цю передачу вмикає фрикціон {x}.", { x: clutches[0] }) : T("Цю передачу вмикають фрикціони {list}.", { list: listed(clutches) })}`;
}

/** Every one of them holds; one that took its time to engage is named. */
function goodText({ gears, heldFor }: GearsSnapshot): string {
  const said = T("Кожна ввімкнулася й протрималася {time}.", { time: secondsWord(heldFor) });
  const [slow] = gears.filter((one) => one.inVain !== null).sort((a, b) => (b.inVain ?? 0) - (a.inVain ?? 0));
  if (slow === undefined) return `${said} ${T("Вищі передачі вмикають ті самі фрикціони.")}`;
  const gear = isGear(slow.name) ? taken(slow.name) : wordOf(slow.name);
  return `${said} ${T("Найдовше коробка вмикала {gear}: {time}.", { gear, time: secondsWord(slow.inVain ?? 0) })}`;
}

/** What the page's quarter says beside the gears; `isKept` where the check stays in the car's history. */
export function orderOfGears(check: SessionState["gears"], isKept: boolean): Order {
  const result = (more: Partial<Order>): Order => ({ ...NOTHING, head: T("Підсумок"), ...more });
  const again = T("Перевірте кабель і запалювання, тоді повторіть.");
  const reading = result({ text: T("Зчитую, яка передача ввімкнена.") });
  if (check === null) return reading;
  if (check === "failed" || check.error !== null || (check.verdict === null && check.state !== "RUNNING")) {
    return result({ big: T("Перевірка не почалася"), text: again });
  }
  const { finding, verdict, gears, now, heldFor, gearboxCodes, engineCodes } = check;
  const failed = gears.filter(isFailed);
  const held = gears.filter(isHeld).length;
  // One that fails at this very moment is still being checked.
  const done = held + failed.filter((one) => one.name !== now?.gear).length;
  const far = T("Перевірено {n} з {m}", { n: done, m: gears.length });
  if (finding === null) {
    if (now === null) return reading;
    return result({ big: far, text: T("Кожна має ввімкнутися й протриматися {time}.", { time: secondsWord(heldFor) }), now: momentOf(now, check), todo: wayOf(now, check) });
  }
  if (finding === "NOT_TOLD") {
    if (verdict === "NO_ANSWER") return result({ big: T("Блок коробки не відповідає"), text: again });
    return result({ big: T("Блок сказав не все"), text: T("Він не каже, яка передача ввімкнена, тож підсумку не буде.") });
  }
  const isAny = held + failed.length > 0;
  const foot =
    [
      verdict === "NO_ANSWER" && isAny ? T("Блок коробки перестав відповідати: це останні числа.") : "",
      isKept && isAny ? T("Підсумок збережено в історії сесій.") : "",
    ]
      .filter((one) => one !== "")
      .join(" ") || null;
  const has = (codes: readonly string[] | null): boolean => codes !== null && codes.length > 0;
  if (failed.length > 0) {
    const isCoded = has(gearboxCodes) || has(engineCodes);
    const steps = [...(isCoded ? [T("Розберіться з кодами.")] : []), T("Повторіть перевірку."), T("Не минає? Покажіть звіт спеціалісту.")];
    return result({
      big: raised(failsWords(failed)),
      text: failedText(failed),
      todo: [{ title: T("Що робити"), text: null, steps, page: isCoded ? "faults" : null, hasReport: "BRIEF" }],
      foot,
    });
  }
  const seeCodes: Todo = { title: T("У блоці коробки є коди"), text: T("Передачі тримаються, та спершу розберіться з кодами."), steps: [], page: "faults" };
  if (finding === "UNFINISHED") {
    if (!isAny) {
      return verdict === "NO_ANSWER"
        ? result({ big: T("Блок коробки не відповідає"), text: again })
        : result({ big: T("Перевірку зупинено"), text: T("Натисніть «Повторити», щоб почати її знову.") });
    }
    return result({
      big: far,
      text: T("Ті, що ввімкнулися, тримаються. Решту не перевірено."),
      todo: has(gearboxCodes) ? [seeCodes] : [{ title: null, text: T("Щоб перевірити всі, натисніть «Повторити»."), steps: [], page: null }],
      foot,
    });
  }
  return result({
    big: T("Усі передачі працюють"),
    text: goodText(check),
    todo: has(gearboxCodes)
      ? [seeCodes]
      : [{ title: T("Коробка все одно смикає?"), text: T("Подивіться коди інших блоків і покажіть коробку спеціалісту."), steps: [], page: "faults" }],
    foot,
  });
}

// ------------------------------------------------------------------ what the history and the report say of it

/** What the check found, in a line. */
export function endOfGears(kept: KeptGears | null): string | null {
  if (kept === null || kept.finding === "NOT_TOLD") return null;
  if (kept.finding === "GOOD") return T("усі передачі вмикаються");
  const failed = kept.gears.filter(isFailed);
  return failed.length > 0 ? failsWords(failed) : T("перевірено {n} з {m}", { n: kept.gears.filter(isHeld).length, m: kept.gears.length });
}

/** Every gear in a row of its own, for the one who is to judge of the gearbox by the report. */
export function figuresOfGears(kept: KeptGears | null): Figures {
  if (kept === null || kept.finding === "NOT_TOLD") return { head: [], lines: [] };
  const result = (one: GearsPlace): string => {
    const slow = one.inVain === null ? null : secondsWord(one.inVain);
    if (isFailed(one)) return T("не вмикається: {time}, коробка лишалася {where}", { time: slow ?? NONE, where: staysIn(one.stayed) });
    if (!isHeld(one)) return T("не перевірено");
    const time = secondsWord(one.seconds);
    return slow === null ? T("{time} без перерви", { time }) : T("{time} без перерви, вмикалася {slow}", { time, slow });
  };
  return {
    head: [T("Передача"), T("Фрикціони"), T("Підсумок")],
    lines: kept.gears.map((one) => [`${one.name} · ${wordOf(one.name)}`, one.clutches.length === 0 ? NONE : listed(one.clutches), result(one)]),
  };
}
