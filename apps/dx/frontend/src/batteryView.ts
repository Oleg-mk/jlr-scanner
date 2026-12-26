import type { BatteryReading, BatteryReadSnapshot, ModuleSurveyEntry } from "./contracts.generated";
import { keepsBattery, plainIdentifier } from "./monitor";
import { voltsText } from "./sayings";
import { ANSWERED, type Block } from "./view";
import { counts, fixed, T, unit, W, whole } from "./words";

/**
 * «Акумулятор» (the owner, 2026-12-15: «Так, додаємо сторінку акумулятора і
 * що нам заважає дати свою оцінку добра-погана, навіть якщо сдд цього не
 * робить»): what the car's own battery monitor keeps, read from the blocks
 * that keep it, and our grade of it. The names are ours, by what JLR's
 * documents say a value is and not by its title: the one titled «Amp Hour
 * Charge Loss» is the charge taken before the pre-delivery inspection and says
 * nothing of wear. The grade stands on three values the car itself counts,
 * each graded by itself, the worst of them the whole (accepted 2026-12-15).
 */

export type Grade = "good" | "warn" | "bad";
export type BatteryGroup = "now" | "park" | "batt" | "count" | "hv";

export const BATTERY_GROUPS: ReadonlyArray<readonly [BatteryGroup, string]> = [
  ["now", W("Зараз")],
  ["park", W("На стоянці")],
  ["batt", W("Батарея")],
  ["count", W("Лічильники")],
  ["hv", W("Тягова батарея")],
];

/** The rows the page names, in its order: the identifier, the group, our name, what it is. */
const ROWS: ReadonlyArray<readonly [string, BatteryGroup, string, string]> = [
  ["4028", "now", W("Заряд"), W("Скільки заряду лишилося, за розрахунком самого авто.")],
  ["cable", "now", W("Напруга на роз’ємі"), W("Її міряє кабель на діагностичному роз’ємі.")],
  ["402A", "now", W("Напруга батареї"), W("Напруга, яку бачить блок контролю батареї.")],
  ["4090", "now", W("Струм батареї"), W("Струм, який іде в батарею або з неї. Поки двигун не працює, батарея віддає.")],
  ["4029", "now", W("Температура батареї"), W("За розрахунком авто. Холодна батарея віддає менше струму і гірше заряджається.")],
  ["0304", "now", W("Задана напруга генератора"), W("Напруга, яку авто задає генератору. Вона має значення, коли двигун працює.")],
  ["4025", "park", W("Витік на стоянці"), W("Струм, який батарея віддає, коли авто замкнене і спить.")],
  ["401D", "park", W("Витік за 15 хвилин"), W("Середній струм замкненого авто за останні 15 хвилин. Поки авто не заснуло, він більший.")],
  ["41F6", "park", W("Реле вимкнення споживачів"), W("Вимикає споживачів, коли авто стоїть. Якщо воно залипне, батарея розряджатиметься.")],
  ["4058", "batt", W("Тип батареї"), W("Записаний в авто: від нього залежить, як авто заряджає батарею і рахує заряд.")],
  ["4027", "batt", W("Вік"), W("Скільки днів батарея працює, за лічильником авто.")],
  ["4020", "batt", W("Скидань даних контролю"), W("Скидання роблять після кожної заміни батареї.")],
  ["41EA", "batt", W("Напруга холодного запуску"), W("Якої напруги авто чекає під час запуску холодного двигуна з теперішнім зарядом.")],
  ["41DA", "batt", W("Система двох батарей"), W("Несправності, які авто знайшло в другій батареї та її контакторах.")],
  ["401E", "count", W("Отримано на ході"), W("Усе, що батарея отримала з увімкненим запалюванням.")],
  ["4021", "count", W("Віддано з увімкненим запалюванням"), W("Усе, що батарея віддала з увімкненим запалюванням.")],
  ["4026", "count", W("Віддано до засинання"), W("Запалювання вимкнене, але споживачі ще працюють.")],
  ["401C", "count", W("Віддано уві сні"), W("Авто замкнене і спить.")],
  ["4047", "count", W("Найменший залишок"), W("Найменше число ампер-годин, до якого доходив розрахунок авто.")],
  ["402E", "count", W("Отримано до продажу"), W("Заряд до передпродажної підготовки. Про знос він не каже нічого.")],
  ["4801", "hv", W("Заряд тягової батареї"), W("Скільки заряду лишилося у високовольтній батареї.")],
  ["480D", "hv", W("Напруга тягової батареї"), W("Напруга всієї високовольтної батареї.")],
  ["4800", "hv", W("Температура тягової батареї"), W("Надто холодна чи гаряча батарея обмежує потужність.")],
  ["4815", "hv", W("Межа потужності заряджання"), W("Скільки батарея зараз може прийняти.")],
  ["4816", "hv", W("Межа потужності віддачі"), W("Скільки батарея зараз може віддати.")],
  ["483F", "hv", W("Різниця між секціями"), W("Чим вона більша, тим нерівніше працюють секції батареї.")],
  ["4840", "hv", W("Найменша напруга секції"), W("Найслабша секція батареї.")],
  ["4841", "hv", W("Середня напруга секції"), W("Середня напруга секцій батареї.")],
  ["4818", "hv", W("Обслуговування батареї"), W("Чи працює режим обслуговування високовольтної батареї.")],
];

/** The older cars' body block keeps the drain as the last day's average; its own name says so. */
const DAY: readonly [string, string] = [W("Витік за добу"), W("Середній струм замкненого авто за останні 24 години.")];
/** The earlier cars' current, in the row of the later ones'. */
const SAME: Record<string, string> = { "4090": "402B" };
/** 4 095 days is all that twelve bits hold: on an F-Type of 2014 the counter stood there, its battery's data never reset. */
export const FULL_COUNT = 4095;
/** 70 % is where a lead-acid battery is to be recharged and below 50 % it is flat; 30 mA is the most a sleeping car should draw; three to five years is a battery's usual life. */
export const CHARGE = [70, 50] as const;
export const DRAIN_MA = 30;
export const YEARS = 5;
/** How the 12 V counters count: in multiples of 90 A·h. */
const TIMES_90_AH = 90;

export const GRADE_WORDS: Record<Grade, readonly [plate: string, whole: string]> = {
  good: [W("добре"), W("Добра")],
  warn: [W("увага"), W("Увага")],
  bad: [W("розряджена"), W("Розряджена")],
};
export const RULE: Record<string, string> = {
  "4028": W("Добре від 70 %. Від 50 до 69 % варто зарядити. Нижче 50 % батарея розряджена."),
  "4025": W("Добре до 30 мА. Якщо більше, якийсь споживач не засинає."),
  "4027": W("Звичайний строк служби — від 3 до 5 років. Після 5 років батарею варто перевірити під навантаженням."),
};

export function gradeOf(id: string, n: number): Grade | null {
  if (id === "4028") return n >= CHARGE[0] ? "good" : n >= CHARGE[1] ? "warn" : "bad";
  if (id === "4025") return n <= DRAIN_MA ? "good" : "warn";
  if (id === "4027") return n < YEARS * 365.25 ? "good" : "warn";
  return null;
}

export interface BatteryType {
  /** "AGM", or nothing for a flooded one. */
  kind: string;
  ah: number;
  cca: number;
}

export interface BatteryRow {
  id: string;
  group: BatteryGroup;
  name: string;
  what: string;
  /** The block that gave it; none for the voltage the cable measures. */
  block: string | null;
  value: string;
  /** The number graded: per cent, milliamperes, days. */
  n: number | null;
  grade: Grade | null;
}

export interface BatteryView {
  rows: BatteryRow[];
  /** The data say a block of this car keeps the battery's values. */
  has: boolean;
  /** Every block that keeps them is one not read yet. */
  unread: boolean;
  /** None of them answered. */
  silent: boolean;
  /** One answered and gave none of the values the page names. */
  withheld: boolean;
  /** The car's own configuration says that it has no battery sensor (2026-12-26). */
  unfitted: boolean;
  /** The cable gave a voltage; one that gives none is not said to measure it. */
  measured: boolean;
  type: BatteryType | null;
  /** Days until half the charge is left at this drain, where the car names its battery's size. */
  stand: number | null;
  /** The worst of the three grades. */
  grade: Grade | null;
}

/** A number as the core gives it: "−10.188" and "50" alike. */
const numberOf = (value: string | null): number | null => {
  if (value === null || value.trim() === "") return null;
  const n = Number(value.replace("−", "-"));
  return Number.isFinite(n) ? n : null;
};

/** A battery type as JLR's own list names it: "AGM 70Ah 760CCA". */
export function typeOf(value: string | null): BatteryType | null {
  const found = /(AGM|Flooded|Varta|Exide)\s*(\d+)\s*Ah\s*(\d+)\s*CCA/i.exec(value ?? "");
  return found === null ? null : { kind: found[1].toUpperCase() === "AGM" ? "AGM" : "", ah: Number(found[2]), cca: Number(found[3]) };
}

/** A current in milliamperes, whatever unit the data give it in. */
function milliamps(n: number, of: string | null): number {
  const in_ = (of ?? "").toLowerCase();
  return Math.abs(in_ === "a" ? n * 1000 : in_ === "ua" ? n / 1000 : n);
}

const ampHours = (n: number): string => `${fixed(n, 1)}\u00a0${T("А·год")}`;
const volts = (n: number, digits: number): string => `${fixed(n, digits)}\u00a0${unit("V")}`;
export const daysWord = (n: number): string => `${whole(n)}\u00a0${counts(n, "день", "дні", "днів")}`;

/**
 * Whether one state of a fault record says a fault: a zero never does; a state
 * the data name says so in its name; a state they do not name does, unless it
 * is a position, which the record keeps beside its faults.
 */
export function isFault(one: BatteryReading): boolean {
  const n = numberOf(one.value);
  if (n === 0) return false;
  const named = (one.named ?? "").trim();
  if (named !== "") return /fault|fail|error|stuck|short|lost/i.test(named) && !/^(no|not)\b|no fault|none|normal|\bok\b/i.test(named);
  return n !== null && !/position/i.test(one.parameter);
}

/** "несправностей немає", or how many the block found, of a record that holds one state for each. */
function faultsOf(readings: BatteryReading[]): string {
  const found = readings.filter(isFault).length;
  return found === 0 ? T("несправностей немає") : T("несправностей: {n}", { n: found });
}

/** What the value says, in the page's units; the number graded beside it. */
function shown(id: string, first: BatteryReading, all: BatteryReading[]): { value: string; n: number | null } {
  const n = numberOf(first.value);
  if (id === "41F6" || id === "41DA") return { value: faultsOf(all), n: null };
  if (id === "4058") {
    // The data name the type; the value stays the number it is.
    const type = typeOf(first.named ?? first.value);
    if (type !== null) return { value: `${type.kind ? `${type.kind} · ` : ""}${type.ah}\u00a0${T("А·год")} · ${type.cca}\u00a0CCA`, n: null };
    return { value: n !== null ? T("номер {n}", { n }) : (first.value ?? "—"), n: null };
  }
  if (id === "4818") {
    const text = (first.named ?? first.value ?? "").trim();
    const off = /^(0|not|no|inactive|off|false)\b/i.test(text) || /not active|inactive/i.test(text);
    return { value: off ? T("не працює") : n !== null || /active|on\b|true/i.test(text) ? T("працює") : text || "—", n: null };
  }
  if (n === null) return { value: first.value ?? "—", n: null };
  switch (id) {
    case "4028":
      return { value: `${Math.round(n)}\u00a0%`, n: Math.round(n) };
    case "4801":
      return { value: `${fixed(n, 1)}\u00a0%`, n: null };
    case "402A":
      return { value: volts(n, 2), n: null };
    case "0304":
    case "41EA":
      return { value: volts(n, 1), n: null };
    case "480D":
      return { value: volts(n, 0), n: null };
    case "483F":
      return { value: volts(n, 3), n: null };
    case "4840":
    case "4841":
      return { value: volts(n, 2), n: null };
    case "4090":
    case "402B":
      return { value: `${fixed(n, 1)}\u00a0${unit("A")}`, n: null };
    case "4029":
    case "4800":
      return { value: `${fixed(n, 0)}\u00a0°C`, n: null };
    case "4025": {
      const ma = Math.round(milliamps(n, first.unit));
      return { value: `${whole(ma)}\u00a0${unit("mA")}`, n: ma };
    }
    case "401D": {
      const ma = milliamps(n, first.unit);
      return ma >= 1000 ? { value: `${fixed(ma / 1000, 2)}\u00a0${unit("A")}`, n: null } : { value: `${whole(ma)}\u00a0${unit("mA")}`, n: null };
    }
    case "4027":
      return { value: daysWord(Math.round(n)), n: Math.round(n) };
    case "4020":
      return { value: whole(n), n: null };
    case "401E":
    case "4021":
    case "4026":
    case "401C":
      return { value: `${whole(n * TIMES_90_AH)}\u00a0${T("А·год")}`, n: null };
    case "4047":
    case "402E":
      return { value: ampHours(n), n: null };
    case "4815":
    case "4816":
      return { value: `${whole(n)}\u00a0${unit("W")}`, n: null };
    default:
      return { value: first.unit ? `${first.value} ${first.unit}` : (first.value ?? "—"), n: null };
  }
}

/** A value the block gave: a refusal, a silence or bytes nothing describes give none. */
const given = (one: BatteryReading): boolean =>
  one.state === "SUCCEEDED" && one.negativeResponse === null && one.value !== null && one.value.trim() !== "";

export function batteryOf(
  blocks: Block[],
  order: ModuleSurveyEntry[],
  snapshot: BatteryReadSnapshot | null,
  millivolts: number | null,
): BatteryView {
  const keepers = new Set(order.filter(keepsBattery).map((entry) => entry.ecuFamily));
  const theirs = blocks.filter((block) => keepers.has(block.id));
  const has = theirs.length > 0;
  const answered = theirs.some((block) => ANSWERED.has(block.state));
  const unread = has && !answered && theirs.every((block) => block.state === "notread" || block.state === "gate");
  const readings = (snapshot?.readings ?? []).filter(given);
  const rows: BatteryRow[] = [];
  for (const [id, group, name, what] of ROWS) {
    if (id === "cable") {
      const says = T(millivolts === null ? W("Кабель її не виміряв.") : what);
      rows.push({ id, group, name: T(name), what: says, block: null, value: voltsText(millivolts), n: null, grade: null });
      continue;
    }
    const ids = [id, SAME[id]].filter(Boolean);
    const first = readings.find((one) => ids.includes(plainIdentifier(one.identifier)));
    if (first === undefined) continue;
    const all = readings.filter((one) => one.ecuFamily === first.ecuFamily && one.identifier === first.identifier);
    const { value, n } = shown(plainIdentifier(first.identifier), first, all);
    const day = id === "4025" && /24 hours/i.test(first.parameter);
    rows.push({
      id,
      group,
      name: T(day ? DAY[0] : name),
      what: T(day ? DAY[1] : what),
      block: first.ecuFamily,
      value,
      n,
      grade: n === null ? null : gradeOf(id, n),
    });
  }
  const by = (id: string) => rows.find((row) => row.id === id);
  const kind = readings.find((one) => plainIdentifier(one.identifier) === "4058");
  const type = typeOf(kind?.named ?? kind?.value ?? null);
  const charge = by("4028")?.n ?? null;
  const drain = by("4025")?.n ?? null;
  const stand =
    type !== null && charge !== null && drain !== null && drain > 0 && charge > CHARGE[1]
      ? Math.floor((((charge - CHARGE[1]) / 100) * type.ah * 1000) / drain / 24)
      : null;
  const graded = rows.filter((row) => row.grade !== null);
  const grade = (["bad", "warn", "good"] as const).find((one) => graded.some((row) => row.grade === one)) ?? null;
  return {
    rows,
    has,
    unread,
    silent: has && !answered && !unread,
    withheld: has && answered && rows.length === 1,
    unfitted: snapshot?.sensor === false,
    measured: millivolts !== null,
    type,
    stand,
    grade,
  };
}

/** An age in the two units a person says it in: «3 р. 6 міс.». */
export function ageText(days: number): string {
  const months = Math.floor(days / 30.44);
  const years = Math.floor(months / 12);
  const rest = months - years * 12;
  return `${years ? `${years}\u00a0${T("р.")}${rest ? " " : ""}` : ""}${rest || !years ? `${rest}\u00a0${T("міс.")}` : ""}`;
}
