import counted from "./counted.json";
import table from "./words.json";

/**
 * The application's own words (the owner, 2026-12-08: three languages, one at
 * a time on the screen). The Ukrainian is the key and stands in the code as a
 * person reads it; the English and the Russian come from `words.json`. What
 * the car's data says - a block's name, a code's words - has its own tables.
 */
export type Language = "uk" | "en" | "ru";

export const LANGUAGES: ReadonlyArray<{ id: Language; short: string; name: string }> = [
  { id: "uk", short: "UA", name: "Українська" },
  { id: "en", short: "EN", name: "English" },
  { id: "ru", short: "RU", name: "Русский" },
];

const KEY = "prowlone-dx.language";
const isLanguage = (id: unknown): id is Language => LANGUAGES.some((one) => one.id === id);

/** The person's own choice; before there is one, the computer's language. */
function first(): Language {
  try {
    const kept = window.localStorage.getItem(KEY);
    if (isLanguage(kept)) return kept;
  } catch {
    // A window that may not keep it asks the computer again.
  }
  const computer = (navigator.languages?.[0] ?? navigator.language ?? "").toLowerCase();
  return computer.startsWith("uk") ? "uk" : computer.startsWith("ru") ? "ru" : "en";
}

let current: Language = first();

export const language = (): Language => current;

export function setLanguage(id: Language): void {
  current = id;
  try {
    window.localStorage.setItem(KEY, id);
  } catch {
    // Kept for this visit.
  }
}

/** Three wordings of one thing, as the data's own tables hold them: Ukrainian, English, Russian. */
export type Wording = readonly [uk: string, en: string, ru: string];

export const said = (words: Wording): string => words[LANGUAGES.findIndex((one) => one.id === current)];

/** Inside a line a name begins small, unless it is an abbreviation. */
export function small(text: string): string {
  if (text.length < 2 || text[1] !== text[1].toLowerCase()) return text;
  // A name stays one: "Terrain Response", and whatever is in Latin letters among ours.
  if (/^[A-Z]/.test(text) && (current !== "en" || /^[A-Z][a-z]+ [A-Z][a-z]/.test(text))) return text;
  return text[0].toLowerCase() + text.slice(1);
}

type Fill = Record<string, string | number>;

const fillIn = (text: string, fill?: Fill): string =>
  fill === undefined ? text : text.replace(/\{(\w+)\}/g, (place, name: string) => (name in fill ? String(fill[name]) : place));

const TABLE = table as unknown as Record<string, readonly [en: string, ru: string]>;
const COUNTED = counted as unknown as Record<string, { en: readonly [string, string]; ru: readonly [string, string, string] }>;

/** A word of ours in the language chosen; `{name}` is filled in. */
export function T(uk: string, fill?: Fill): string {
  const other = TABLE[uk];
  const text = current === "uk" || other === undefined ? uk : other[current === "en" ? 0 : 1];
  return fillIn(text, fill);
}

/** Marks a word kept in a table of the code, to be said later by `T`. */
export const W = (uk: string): string => uk;

function slavic(count: number, one: string, few: string, many: string): string {
  const hundred = Math.abs(count) % 100;
  const ten = hundred % 10;
  if (hundred > 10 && hundred < 20) return many;
  if (ten === 1) return one;
  return ten > 1 && ten < 5 ? few : many;
}

/** The word that goes with a number: Ukrainian and Russian count in three forms, English in two. */
export function counts(count: number, one: string, few: string, many: string): string {
  const forms = COUNTED[one];
  if (current === "uk" || forms === undefined) return slavic(count, one, few, many);
  return current === "en" ? forms.en[Math.abs(count) === 1 ? 0 : 1] : slavic(count, ...forms.ru);
}

export const blocks = (count: number): string => `${count} ${counts(count, "блок", "блоки", "блоків")}`;
export const codes = (count: number): string => `${count} ${counts(count, "код", "коди", "кодів")}`;
/** "in 3 blocks". */
export const inBlocks = (count: number): string => counts(count, "блоці", "блоках", "блоках");

/** 150 134 and 12,6 in Ukrainian and Russian, 150,134 and 12.6 in English. */
export const whole = (value: number): string =>
  String(Math.round(value)).replace(/\B(?=(\d{3})+(?!\d))/g, current === "en" ? "," : " ");
export const decimal = (value: number | string): string => String(value).replace(/[.,]/, current === "en" ? "." : ",");
/** A line of its own begins with a capital. */
export const raised = (text: string): string => text.charAt(0).toUpperCase() + text.slice(1);

/** A number to so many places, grouped and signed as the language writes it: «−10,2», «4 041,3», «4,041.3». */
export function fixed(value: number, digits: number): string {
  const [entire, part] = Math.abs(value).toFixed(digits).split(".");
  const sign = value < 0 && Number(Math.abs(value).toFixed(digits)) !== 0 ? "−" : "";
  return `${sign}${whole(Number(entire))}${part === undefined ? "" : (current === "en" ? "." : ",") + part}`;
}

const UNITS = {
  V: ["В", "V", "В"],
  A: ["А", "A", "А"],
  mA: ["мА", "mA", "мА"],
  W: ["Вт", "W", "Вт"],
  km: ["км", "km", "км"],
  L: ["л", "l", "л"],
  s: ["с", "s", "с"],
} as const satisfies Record<string, Wording>;

export const unit = (code: keyof typeof UNITS): string => said(UNITS[code]);

const MONTHS: Record<Language, readonly string[]> = {
  uk: ["січня", "лютого", "березня", "квітня", "травня", "червня", "липня", "серпня", "вересня", "жовтня", "листопада", "грудня"],
  en: ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"],
  ru: ["января", "февраля", "марта", "апреля", "мая", "июня", "июля", "августа", "сентября", "октября", "ноября", "декабря"],
};

/** 3 грудня 2026 · 3 December 2026 · 3 декабря 2026. */
export const day = (date: Date): string => `${date.getDate()} ${MONTHS[current][date.getMonth()]} ${date.getFullYear()}`;

/** 03.12.2026 · 3 Dec 2026 · 03.12.2026: where there is little room. */
export function dayShort(date: Date): string {
  if (current === "en") return `${date.getDate()} ${MONTHS.en[date.getMonth()].slice(0, 3)} ${date.getFullYear()}`;
  const two = (n: number) => String(n).padStart(2, "0");
  return `${two(date.getDate())}.${two(date.getMonth() + 1)}.${date.getFullYear()}`;
}

/** 09:05. */
export const clock = (date: Date): string => [date.getHours(), date.getMinutes()].map((n) => String(n).padStart(2, "0")).join(":");

/** A text the data gives by language: ours first, then the data's own, then English. */
export function fromData(ours: Record<string, string>, theirs: Record<string, string>, english: string | null): string | null {
  if (current === "en") return english;
  const code = current === "uk" ? "ukr" : "rus";
  return ours[code] ?? theirs[code] ?? english;
}
