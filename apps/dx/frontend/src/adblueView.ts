import type { AdBlueFault, AdBlueLevel, AdBlueRoad, AdBlueSays, AdBlueSnapshot, CheckReading, KeptAdBlue } from "./contracts.generated";
import { listed } from "./sayings";
import type { SessionState } from "./session";
import type { Figures } from "./sessionsView";
import { figureOf, NONE, NOTHING, unbroken, type Fact, type MarkId, type Moment, type Order, type Tile, type Todo } from "./trialView";
import { counts, fixed, T, unit } from "./words";

/**
 * SDD's two checks of the exhaust fluid (ADR-0059), told as the drawing the owner approved tells them («Так, будуємо»,
 * 2026-12-29): how much is in the tank and how much more goes in, and the drive on which the engine tries the catalyst
 * that lives on it. The core reads, judges and leads; here is how that is said.
 */

const litresOf = (value: number): string => unbroken(`${fixed(value, 1)} ${unit("L")}`);
const warmthOf = (value: number | null): string => figureOf(value, "degC");
const span = (from: number, to: number, digits: number): string => `${fixed(from, digits)}–${fixed(to, digits)}`;
/** «12:40», as a clock has it. */
const clockOf = (seconds: number): string => `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
/** «3 хвилини»: for how long. */
const longOf = (minutes: number): string => unbroken(`${minutes} ${counts(minutes, "хвилину", "хвилини", "хвилин")}`);
/** Sentences one after another. */
const joined = (parts: readonly string[]): string => parts.filter((one) => one !== "").join(" ");

/** The larger of the two tanks a car may have, where nothing has said which it is: «9,1 або 16,0 л». */
const fullOf = ({ full, orFull }: AdBlueLevel): string =>
  orFull === null ? litresOf(full) : T("{one} або {other}", { one: fixed(full, 1), other: litresOf(orFull) });

const isOn = (seen: AdBlueSnapshot | null): boolean => seen === null || seen.state === "RUNNING";
/** Everything is still to be asked once. */
const isAsking = (seen: AdBlueSnapshot | null): boolean =>
  seen === null || (seen.state === "RUNNING" && (seen.road === null ? seen.faults === null : seen.road.hint === "READING"));

// ------------------------------------------------------------------ the numbers of this moment

/** One thing at a time: a cross stands on the number the box beside speaks of, and on no other. */
function wrongOf(seen: AdBlueSnapshot): "catalyst" | "ammonia" | null {
  const hint = seen.state === "RUNNING" ? seen.road?.hint : undefined;
  if (hint === "WARM_UP") return "catalyst";
  if (hint !== "MORE_GAS" && hint !== "LESS_GAS") return null;
  return seen.moment.catalyst.fits === false ? "catalyst" : "ammonia";
}

export function tilesOf(seen: AdBlueSnapshot | null): Tile[] {
  const unknown = isAsking(seen) ? T("зчитую…") : T("блок не каже");
  const wrong = seen === null ? null : wrongOf(seen);
  const tile = (which: "catalyst" | "ammonia", title: string, digits: number, figure: string, standing: string): Tile => {
    const { value, min, max, fits }: CheckReading = seen?.moment[which] ?? { value: null, min: null, max: null, fits: null };
    if (value === null) return { title, words: unknown, figure: NONE };
    const mark: MarkId | null = fits === null ? null : fits ? "GOOD" : wrong === which ? "BAD" : null;
    if (mark === null || min === null || max === null) return { title, words: standing, figure };
    return { title, words: T("треба {n}", { n: span(min, max, digits) }), figure, mark };
  };
  const { fluid, catalyst, ammonia } = seen?.moment ?? { fluid: null, catalyst: null, ammonia: null };
  const wanted = catalyst?.min == null || catalyst.max === null || seen?.hasDrive !== true ? null : span(catalyst.min, catalyst.max, 0);
  return [
    fluid?.value == null
      ? { title: T("Рідина в баку"), words: unknown, figure: NONE }
      : { title: T("Рідина в баку"), words: T("замерзає при −11 °C"), figure: warmthOf(fluid.value) },
    tile("catalyst", T("Каталізатор"), 0, warmthOf(catalyst?.value ?? null), wanted === null ? T("зараз") : T("у дорозі {n}", { n: wanted })),
    tile("ammonia", T("Запас аміаку"), 1, ammonia?.value == null ? NONE : fixed(ammonia.value, 1), T("у каталізаторі")),
    { title: T("Час у дорозі"), words: roadWords(seen), figure: seen?.road == null ? NONE : clockOf(seen.road.seconds) },
  ];
}

function roadWords(seen: AdBlueSnapshot | null): string {
  if (seen?.road != null) {
    if (seen.state === "RUNNING") return T("звичайно до 20 хвилин");
    return seen.finding === "CATALYST_GOOD" || seen.finding === "CAUSE_REMAINS" ? T("поїздку закінчено") : T("поїздку зупинено");
  }
  const finding = seen?.finding ?? null;
  if (seen?.hasDrive === false || finding === "MAY_ADD" || finding === "ENOUGH" || finding === "TOO_FULL") return T("поїздка не потрібна");
  if (finding === "DRIVE_NEEDED") return T("звичайно до 20 хвилин");
  return finding === "FAULTS" ? T("спершу коди") : T("спершу рівень");
}

// ------------------------------------------------------------------ the tank

/** The tank drawn by its litres: every place in hundredths of its height. */
export interface Tank {
  marks: ReadonlyArray<readonly [at: number, words: string]>;
  full: readonly [at: number, words: string];
  /** None where the sensor sees no level. */
  level: readonly [at: number, words: string] | null;
  /** What still goes in, and its words where there is room for them. */
  room: { height: number; words: string | null } | null;
  when: string;
  /** The whole of it, for one who does not see it. */
  said: string;
}

/** The empty space over a full tank; and the least height the words on the room go into. */
const OVER = 1.1;
const HAS_WORDS = 18;

export function tankOf(level: AdBlueLevel): Tank {
  const { litres, full, orFull, room } = level;
  const top = full * OVER;
  const up = (at: number): number => Math.min(100, Math.max(0, (100 * at) / top));
  const step = full > 12 ? 4 : 2;
  const marks = Array.from({ length: Math.floor((top - 1) / step) + 1 }, (_, at) => [up(at * step), String(at * step)] as const);
  const brim = orFull === null ? fixed(full, 1) : T("{one} або {other}", { one: fixed(full, 1), other: fixed(orFull, 1) });
  const height = litres === null || room === null || room <= 0 ? 0 : up(full) - up(litres);
  return {
    marks,
    full: [up(full), T("повний {n}", { n: brim })],
    level: litres === null ? null : [up(litres), litresOf(litres)],
    room: height <= 0 || room === null ? null : { height, words: height > HAS_WORDS ? litresOf(room) : null },
    when: litres === null ? T("невідомо") : level.isFromBefore ? T("до поїздки") : T("у баку"),
    said:
      litres === null
        ? T("Скільки в баку, датчик не бачить; повний {full}", { full: fullOf(level) })
        : joined([T("У баку {litres}, повний {full}.", { litres: litresOf(litres), full: fullOf(level) }), height > 0 ? T("Можна долити {n}.", { n: litresOf(room ?? 0) }) : ""]),
  };
}

const ofKind = (faults: readonly AdBlueFault[], says: AdBlueSays): string[] => faults.filter((one) => one.inForce && one.says === says).map((one) => one.code);
const named = (codes: readonly string[]): string => T(codes.length === 1 ? T("Код {codes}") : T("Коди {codes}"), { codes: listed(codes) });

/** What the engine's block keeps of the fluid and its catalyst: the gravest of it, by its codes. */
export function codesOf(seen: AdBlueSnapshot | null): Fact {
  const faults = seen?.faults ?? null;
  if (faults === null) {
    return isOn(seen) ? { mark: "WAITING", words: T("Коди двигуна"), note: T("зчитую…") } : { mark: "SILENT", words: T("Коди двигуна"), note: T("блок не каже") };
  }
  const [broken, low, warns] = [ofKind(faults, "FAULT"), ofKind(faults, "LOW"), ofKind(faults, "WARNING")];
  if (broken.length > 0) return { mark: "BAD", words: named(broken), note: T("збій очищення вихлопу") };
  if (low.length > 0) return { mark: "WARN", words: named(low), note: T("авто каже, що AdBlue мало") };
  if (warns.length > 0) return { mark: "WARN", words: named(warns), note: T("попередження про AdBlue") };
  const kept = faults.map((one) => one.code);
  if (kept.length === 0) return { mark: "GOOD", words: T("Коди про AdBlue"), note: T("у блоці двигуна їх немає") };
  return { mark: "GOOD", words: named(kept), note: kept.length === 1 ? T("уже не діє, можна стерти") : T("уже не діють, можна стерти") };
}

// ------------------------------------------------------------------ the catalyst

/** How warm it is across and how much ammonia it holds upwards, in hundredths of the map. */
export interface Chart {
  /** Where both are as they should be. */
  zone: string;
  trail: string | null;
  dot: { left: number; top: number; tone: "idle" | "off" | "" } | null;
}

const WARMEST = 400;
const FULLEST = 5;
const across = (warmth: number): number => (100 * Math.min(WARMEST, Math.max(0, warmth))) / WARMEST;
const down = (ammonia: number): number => 100 - (100 * Math.min(FULLEST, Math.max(0, ammonia))) / FULLEST;
const drawn = (points: ReadonlyArray<readonly [warmth: number, ammonia: number]>): string => points.map(([warmth, ammonia]) => `${across(warmth)},${down(ammonia)}`).join(" ");
export const WARMTHS: ReadonlyArray<readonly [at: number, words: string]> = [0, 100, 200, 300, WARMEST].map((at) => [across(at), String(at)] as const);
export const AMOUNTS: ReadonlyArray<readonly [at: number, words: string]> = [1, 2, 3, 4].map((at) => [down(at), String(at)] as const);

export function chartOf({ zone, moment: { catalyst, ammonia }, road, state }: AdBlueSnapshot): Chart {
  // A part of it narrower than a degree is only where two of SDD's steps meet: drawn, it would be a whisker.
  const parts = zone.filter(({ from, to }) => to - from >= 1);
  const over = parts.flatMap(({ from, to, max }) => [[from, max] as const, [to, max] as const]);
  const under = [...parts].reverse().flatMap(({ from, to, min }) => [[to, min] as const, [from, min] as const]);
  const isOff = state === "RUNNING" && (catalyst.fits === false || ammonia.fits === false);
  return {
    zone: drawn([...over, ...under]),
    trail: road === null || road.trail.length < 2 ? null : drawn(road.trail.map((one) => [one.catalyst, one.ammonia] as const)),
    dot:
      catalyst.value === null || ammonia.value === null
        ? null
        : { left: across(catalyst.value), top: down(ammonia.value), tone: road === null ? "idle" : isOff ? "off" : "" },
  };
}

/** What the engine needs for its trial, one after the other: on the drive its mark and its state change, and the names stand. */
export function factsOf({ moment, road, state }: AdBlueSnapshot): Fact[] {
  const { pressure, sensors, ordinary, storing, engineRuns } = moment;
  const drives = road !== null;
  const isLost = state === "RUNNING" && road?.hint === "PRESSURE_LOST";
  const states: ReadonlyArray<readonly [words: string, state: readonly [mark: MarkId, note: string]]> = [
    [
      T("Тиск AdBlue"),
      pressure === true
        ? ["GOOD", T("є, рідина подається")]
        : isLost
          ? ["BAD", T("зник, подивіться коди")]
          : drives
            ? ["LEARNING", T("з’явиться, як прогріється")]
            : ["WAITING", T("з’явиться в дорозі")],
    ],
    [T("Датчики NOx"), sensors === true ? ["GOOD", T("прогрілися, працюють")] : drives ? ["LEARNING", T("ще прогріваються")] : ["WAITING", T("прогріються в дорозі")]],
    [
      T("Режим двигуна"),
      engineRuns === false
        ? ["WAITING", T("двигун стоїть")]
        : ordinary === true
          ? ["GOOD", T("звичайний")]
          : ordinary === false && drives
            ? ["WARN", T("схоже, випалює сажу")]
            : ["WAITING", T("важливий лише в дорозі")],
    ],
    [T("Накопичення аміаку"), storing === true ? ["GOOD", storingOf(road)] : drives ? ["LEARNING", inZoneOf(road)] : ["WAITING", T("почнеться в дорозі")]],
  ];
  return states.map(([words, [mark, note]]) => ({ mark, words, note }));
}

const minutesOf = (seconds: number): number => Math.floor(seconds / 60);

/** For how long the catalyst has been storing. */
function storingOf(road: AdBlueRoad | null): string {
  if (road?.storingSeconds == null) return T("триває");
  return road.storingSeconds < 60 ? T("щойно почалося") : T("уже {time}", { time: longOf(minutesOf(road.storingSeconds)) });
}

/** For how long both have been right, of the minutes that takes. */
function inZoneOf({ rightSeconds, minutes }: AdBlueRoad): string {
  if (rightSeconds === 0) return T("треба {n} у зоні", { n: longOf(minutes) });
  if (rightSeconds >= 60 * minutes) return T("у зоні вже {time}", { time: longOf(minutesOf(rightSeconds)) });
  return T("у зоні {now} з {n}", { now: minutesOf(rightSeconds), n: longOf(minutes) });
}

// ------------------------------------------------------------------ what to do

const todo = (title: string | null, text: string | null, more: Partial<Todo> = {}): Todo => ({ title, text, steps: [], page: null, ...more });
const steady = (): Moment => ({ mark: "NEXT", title: T("Тримайте 65–80 км/год"), text: T("рівно, без різких розгонів") });
const pour = (): Todo =>
  todo(T("Як долити"), null, { steps: [T("Вимкніть запалювання."), T("Долийте AdBlue."), T("Увімкніть запалювання й натисніть «Повторити».")] });
const drive = (isMain: boolean) => ({ start: { words: T("Почати поїздку"), isMain } });
const setOut = (): Todo =>
  todo(T("Як поїхати"), null, {
    steps: [T("Удвох: ноутбук у пасажира."), T("Рівно, 65–80 км/год, до 20 хвилин."), T("Сторінка скаже, коли додати газу чи зменшити.")],
    ...drive(true),
  });

/** SDD waits for the fluid's pressure until the catalyst is so warm. */
const WARM_FROM = 150;

/** While the car is driven: what is going on, and what the driver does about it at this very moment. */
function leading(check: AdBlueSnapshot, road: AdBlueRoad): Partial<Order> {
  const { catalyst, ammonia } = check.moment;
  const end = road.tellsTheEnd
    ? T("Двигун перевірить каталізатор, і попередження згасне. Сторінка скаже, коли.")
    : T("Двигун перевірить каталізатор, і попередження на панелі приладів згасне. Тоді натисніть «Зупинити».");
  const said = (big: string, text: string | null, now: Moment | null = steady()): Partial<Order> => ({ big, text, now, todo: [todo(T("Чим закінчиться"), end)] });
  const isByAmmonia = catalyst.fits === true;
  const outside = joined([T("Поза зоною двигун каталізатора не перевірить."), road.rightSeconds > 0 ? T("Час у зоні не пропав.") : ""]);
  /** «318 °C, треба не більш як 300». */
  const against = (): string =>
    isByAmmonia
      ? ammonia.value === null || ammonia.min === null || ammonia.max === null
        ? ""
        : ammonia.value < ammonia.min
          ? T("запас {now}, треба не менш як {n}", { now: fixed(ammonia.value, 1), n: fixed(ammonia.min, 1) })
          : T("запас {now}, треба не більш як {n}", { now: fixed(ammonia.value, 1), n: fixed(ammonia.max, 1) })
      : catalyst.value === null || catalyst.min === null || catalyst.max === null
        ? ""
        : catalyst.value < catalyst.min
          ? T("{now}, треба не менш як {n}", { now: warmthOf(catalyst.value), n: fixed(catalyst.min, 0) })
          : T("{now}, треба не більш як {n}", { now: warmthOf(catalyst.value), n: fixed(catalyst.max, 0) });
  switch (road.hint) {
    case "READING":
      return { text: T("Зчитую, що робить двигун.") };
    case "START_THE_ENGINE":
      return said(T("Двигун стоїть"), T("Каталізатор прогріється лише в дорозі."), { mark: "NEXT", title: T("Заведіть двигун"), text: T("і рушайте") });
    case "UNTOLD":
      return said(T("Їдьте рівно"), T("Наскільки гарячий каталізатор, двигун не каже, тож тримайтеся швидкості."));
    case "LET_IT_FINISH":
      return said(T("Двигун зайнятий іншим"), T("Схоже, він випалює сажу. Доки не закінчить, каталізатора не перевірить."), { mark: "NEXT", title: T("Їдьте далі"), text: T("дайте йому закінчити") });
    case "WARM_UP":
      return said(T("Каталізатор прогрівається"), T("Коли він нагріється до {n}, з’явиться тиск AdBlue.", { n: warmthOf(WARM_FROM) }));
    case "PRESSURE_LOST":
      return {
        ...said(T("Тиск AdBlue зник"), T("Без нього двигун каталізатора не перевірить. Причину шукайте за кодами."), {
          mark: "BAD",
          title: T("Зупиніться"),
          text: T("коли це буде безпечно"),
        }),
        todo: [todo(null, null, { page: "faults" })],
      };
    case "MORE_GAS":
      return isByAmmonia
        ? said(T("Аміаку забагато"), outside, { mark: "BAD", title: T("Трохи більше газу"), text: against() })
        : said(T("Каталізатор ще холодний"), outside, { mark: "BAD", title: T("Трохи більше газу"), text: against() });
    case "LESS_GAS":
      return said(isByAmmonia ? T("Аміаку замало") : T("Каталізатор надто гарячий"), outside, { mark: "BAD", title: T("Трохи менше газу"), text: against() });
    case "WAIT_FOR_THE_PRESSURE":
      return said(T("Чекаємо на тиск AdBlue"), T("Точка в зоні. Тиск з’явиться сам, поки ви їдете."));
    case "WAIT_FOR_THE_SENSORS":
      return said(T("Чекаємо на датчики NOx"), T("Точка в зоні. Датчики прогріються самі, поки ви їдете."));
    case "HOLD": {
      const left = Math.ceil((60 * road.minutes - road.rightSeconds) / 60);
      return said(
        T("Їдьте так само"),
        left > 0 ? T("Точка в зоні. Ще {time}, і каталізатор почне накопичувати аміак.", { time: longOf(left) }) : T("Точка в зоні. Каталізатор ось-ось почне накопичувати аміак."),
      );
    }
    case "HOLD_ON":
      return said(T("Їдьте так само"), T("Каталізатор накопичує аміак. Далі двигун сам його перевірить."));
    case "SEE_THE_WARNING":
      return said(T("Двигун перевірив каталізатор"), T("Дивлюся, чи згасло попередження."), { mark: "NEXT", title: T("Їдьте далі"), text: T("ще пів хвилини") });
  }
}

/** Standing: how much there is, and what of the catalyst. */
function standing(check: AdBlueSnapshot, level: AdBlueLevel | null): Partial<Order> {
  const { finding, catalyst, hasDrive } = check;
  const faults = check.faults ?? [];
  const litres = level?.litres ?? null;
  const room = level?.room ?? 0;
  /** A larger tank that car may have as well. */
  const other = level?.orFull == null || litres === null ? "" : T("Бак буває на {both}: якщо у вас більший, увійде ще {n}.", { both: fullOf(level), n: litresOf(level.orFull - Math.max(litres, level.full)) });
  const ofCatalyst = (): Todo[] => {
    if (!hasDrive) return [];
    if (check.faults === null) return [todo(T("Каталізатор"), T("Кодів двигуна не зчитано: подивіться, чи немає попередження на панелі приладів."))];
    if (catalyst === "TRIED") return [todo(T("Каталізатор"), T("Двигун уже перевірив його сам, попереджень немає."))];
    if (catalyst === "UNTOLD") return [todo(T("Каталізатор"), T("Попереджень немає, тож поїздка не потрібна."))];
    return [todo(T("Каталізатор"), T("Після стирання кодів двигун його ще не перевіряв. Попереджень немає, та перевірити можна й зараз, поїздкою."), drive(false))];
  };
  switch (finding) {
    case "MAY_ADD":
      return {
        big: T("Можна долити {n}", { n: litresOf(room) }),
        text: joined([T("Більше не лийте: переповнений бак датчик не міряє."), other]),
        todo: [pour(), ...ofCatalyst()],
      };
    case "ENOUGH":
      return { big: T("AdBlue досить"), text: joined([T("У баку {litres}, повний {full}.", { litres: litresOf(litres ?? 0), full: litresOf(level?.full ?? 0) }), other]), todo: ofCatalyst() };
    case "ADD_FIRST":
      return {
        big: T("Долийте AdBlue"),
        text: joined([T("Авто попереджає, що його мало. Можна долити {n}, більше не лийте.", { n: litresOf(room) }), other]),
        todo: [pour()],
      };
    case "TOO_FULL":
      return {
        big: T("Бак переповнений"),
        text: T("У баку {litres}, а повний — {full}. Злийте {n} і повторіть.", { litres: litresOf(litres ?? 0), full: litresOf(level?.full ?? 0), n: litresOf(Math.abs(room)) }),
        todo: [],
      };
    case "UNSEEN":
      return {
        big: T("Датчик не бачить рівня"),
        text: T("Так буває, коли бак майже порожній або переповнений."),
        todo: [
          todo(T("Щойно доливали?"), T("Бак переповнений. Злийте 1 л і повторіть.")),
          todo(T("Давно не доливали?"), T("Долийте 5 л і повторіть.")),
          todo(T("Знову нічого?"), T("Злийте бак до дна, залийте 5 л і повторіть.")),
        ],
      };
    case "SENSOR_OPEN":
      return {
        big: T("Датчик у баку не під’єднано"),
        text: T("І рівень, і температура — нуль: коло датчика розірване."),
        todo: [todo(T("Що перевірити"), null, { steps: [T("Роз’єм датчика на баку AdBlue."), T("Проводи від нього до блока двигуна.")], page: "faults" })],
      };
    case "FAULTS": {
      const broken = ofKind(faults, "FAULT");
      return broken.length > 0
        ? {
            big: T("Спершу несправність"),
            text: T("{codes}: несправність очищення вихлопу. Доки її не усунуто, доливання й поїздка не допоможуть.", { codes: named(broken) }),
            todo: [todo(null, null, { page: "faults" })],
          }
        : {
            big: T("Авто попереджає про AdBlue"),
            text: T("{codes}. Причину шукайте на сторінці «Несправності».", { codes: named(ofKind(faults, "WARNING")) }),
            todo: [todo(null, null, { page: "faults" })],
          };
    }
    default:
      return {
        big: T("Потрібна поїздка"),
        text: T("AdBlue досить, та двигун ще не перевірив каталізатор. Він робить це лише в дорозі."),
        todo: [setOut()],
      };
  }
}

/** The drive is over. */
function driven(check: AdBlueSnapshot, road: AdBlueRoad): Partial<Order> {
  const { finding, verdict } = check;
  const report = todo(T("Збережіть звіт"), null, { hasReport: true });
  if (finding === "CATALYST_GOOD") {
    const kept = (check.faults ?? []).filter((one) => one.says === "WARNING" && !one.inForce).map((one) => one.code);
    const clear =
      kept.length === 0
        ? []
        : kept.length === 1
          ? [todo(T("Лишився код {code}", { code: kept[0] }), T("Тепер його можна стерти: причини вже немає."), { page: "faults" })]
          : [todo(T("Лишилися коди {codes}", { codes: listed(kept) }), T("Тепер їх можна стерти: причини вже немає."), { page: "faults" })];
    return { big: T("Каталізатор у порядку"), text: T("Двигун перевірив його сам. Попередження має згаснути."), todo: [...clear, report] };
  }
  if (finding === "CAUSE_REMAINS") {
    return {
      big: T("Попередження лишилося"),
      text: T("Двигун перевірив каталізатор, але авто попереджає й далі. Причину шукайте за кодами."),
      todo: [todo(null, null, { page: "faults", hasReport: true })],
    };
  }
  if (verdict === "NO_ANSWER") {
    return { big: T("Блок двигуна не відповідає"), text: T("Поїздку перервано. Перевірте кабель і запалювання, тоді почніть її знову."), todo: [todo(null, null, drive(true))] };
  }
  if (road.tellsTheEnd) {
    return {
      big: T("Поїздку зупинено"),
      text: T("Двигун ще не перевірив каталізатор. Щоб їхати далі, натисніть «Почати поїздку»."),
      todo: [todo(null, null, drive(true))],
    };
  }
  return {
    big: T("Поїздку закінчено"),
    text: T("Попередження на панелі приладів згасло? Тоді каталізатор у порядку. Якщо ні, їдьте далі."),
    todo: [todo(null, null, drive(true)), report],
  };
}

export function orderOf(check: SessionState["adblue"], isKept: boolean): Order {
  const result = (more: Partial<Order>): Order => ({ ...NOTHING, head: T("Підсумок"), ...more });
  const again = T("Перевірте кабель і запалювання, тоді повторіть.");
  const reading = result({ text: T("Зчитую, скільки AdBlue в баку.") });
  if (check === null) return reading;
  if (check === "failed" || check.error !== null || (check.verdict === null && check.state !== "RUNNING")) {
    return result({ big: T("Перевірка не почалася"), text: again });
  }
  const { state, verdict, finding, road, level } = check;
  if (state === "RUNNING") {
    if (road !== null) return result(leading(check, road));
    if (level === null) return reading;
    return result({
      big: T("Міряю рівень"),
      text: T("Датчикові треба пів хвилини після ввімкнення запалювання. Лишилося {n} с.", { n: level.settlesIn }).replace(/(\d) (?=\p{L}+\.$)/u, "$1\u00a0"),
    });
  }
  if (finding === "NOT_FITTED") return result({ big: T("Бака AdBlue в цьому авто немає"), text: T("Так каже сам двигун.") });
  if (road === null && (finding === null || (finding === "NOT_TOLD" && verdict !== "DONE"))) {
    if (verdict === "NO_ANSWER") return result({ big: T("Блок двигуна не відповідає"), text: again });
    return result({ big: T("Перевірку зупинено"), text: T("Натисніть «Повторити», щоб почати її знову.") });
  }
  if (finding === "NOT_TOLD") {
    return result({ big: T("Блок двигуна не каже"), text: T("Скільки AdBlue в баку, він не відповів. Перегляньте коди несправностей."), todo: [todo(null, null, { page: "faults" })] });
  }
  const said = road === null ? standing(check, level) : driven(check, road);
  return result({ ...said, foot: isKept && finding !== null ? T("Підсумок збережено в історії сесій.") : null });
}

// ------------------------------------------------------------------ the history and the report

/** How it ended, in a line: for the history and the report. */
export function endOfAdBlue(kept: KeptAdBlue | null): string | null {
  if (kept === null) return null;
  const { finding, level, faults } = kept;
  const held = level?.litres == null ? null : litresOf(level.litres);
  const inTank = (what: string): string => (held === null ? what : T("у баку {litres}, {what}", { litres: held, what }));
  switch (finding) {
    case "MAY_ADD":
      return inTank(T("можна долити {n}", { n: litresOf(level?.room ?? 0) }));
    case "ENOUGH":
      return inTank(T("доливати не треба"));
    case "ADD_FIRST":
      return inTank(T("авто каже, що мало"));
    case "TOO_FULL":
      return inTank(T("бак переповнений"));
    case "UNSEEN":
      return T("датчик не бачить рівня");
    case "SENSOR_OPEN":
      return T("датчик у баку не під’єднано");
    case "FAULTS":
      return inTank(T("несправність: {codes}", { codes: listed((faults ?? []).filter((one) => one.inForce).map((one) => one.code)) }));
    case "DRIVE_NEEDED":
      return inTank(T("потрібна поїздка"));
    case "CATALYST_GOOD":
      return T("каталізатор у порядку");
    case "CAUSE_REMAINS":
      return T("після поїздки попередження лишилося");
    case "NOT_FINISHED":
      return T("поїздку не закінчено");
    default:
      return null;
  }
}

/** Its numbers and its codes, for the one who judges by the report. */
export function figuresOfAdBlue(kept: KeptAdBlue | null): Figures {
  if (kept === null || endOfAdBlue(kept) === null) return { head: [], lines: [] };
  const { level, faults, drove } = kept;
  const lines: string[][] = [];
  if (level !== null) {
    lines.push([level.isFromBefore ? T("У баку до поїздки") : T("У баку"), level.litres === null ? T("датчик не бачить") : litresOf(level.litres)], [T("Повний бак"), fullOf(level)]);
  }
  if (faults !== null) {
    const said = faults.map((one) => (one.inForce ? one.code : T("{code} (уже не діє)", { code: one.code })));
    lines.push([T("Коди про AdBlue"), said.length === 0 ? T("немає") : said.join(", ")]);
  }
  if (drove !== null) lines.push([T("Час у дорозі"), clockOf(drove)]);
  return { head: [T("Що виміряно"), T("Значення")], lines };
}
