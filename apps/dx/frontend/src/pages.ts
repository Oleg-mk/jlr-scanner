import { T, W } from "./words";

export type PageId = "overview" | "faults" | "cause" | "network" | "live" | "tests" | "configuration" | "sessions" | "mileage" | "battery" | "stopstart" | "misfire" | "gearbox" | "fueltrim" | "adblue" | "model";

export interface PageName {
  id: PageId;
  /** In the menu. */
  label: string;
  /** Over the page's name, and the name. */
  over: string;
  title: string;
  /** The key that leads back to it, on a page one of its own keys led to. */
  back: string;
  /** Connected to the core; the others say that they are in work. */
  ready: boolean;
}

export const WORKSPACE: readonly PageName[] = [
  { id: "overview", label: W("Огляд"), over: W("01 / Стан автомобіля"), title: W("Огляд систем"), back: W("Повернутися до огляду"), ready: true },
  { id: "faults", label: W("Несправності"), over: W("02 / Несправності"), title: W("Коди несправностей"), back: W("Повернутися до несправностей"), ready: true },
  { id: "cause", label: W("Пошук причини"), over: W("03 / Пошук причини"), title: W("Пошук причини"), back: W("Повернутися до пошуку причини"), ready: true },
  { id: "network", label: W("Модулі / мережа"), over: W("04 / Блоки"), title: W("Мережа автомобіля"), back: W("Повернутися до мережі"), ready: true },
  { id: "live", label: W("Поточні дані"), over: W("05 / Поточні дані"), title: W("Поточні параметри"), back: W("Повернутися до поточних даних"), ready: true },
  { id: "tests", label: W("Тести та сервіс"), over: W("06 / Тести та сервіс"), title: W("Тести та сервіс"), back: W("Повернутися до тестів і сервісу"), ready: true },
  { id: "configuration", label: W("Конфігурація"), over: W("07 / Конфігурація"), title: W("Конфігурація і програми блоків"), back: W("Повернутися до конфігурації"), ready: true },
  { id: "sessions", label: W("Історія сесій"), over: W("08 / Історія"), title: W("Історія сесій"), back: W("Повернутися до історії сесій"), ready: true },
];
export const CHECKS: readonly PageName[] = [
  {
    id: "mileage",
    label: W("Пам’ять авто"),
    over: W("09 / Перевірки"),
    title: W("Пам’ять авто"),
    back: W("Повернутися до пам’яті авто"),
    ready: true,
  },
  { id: "battery", label: W("Акумулятор"), over: W("10 / Перевірки"), title: W("Акумулятор"), back: W("Повернутися до акумулятора"), ready: true },
  { id: "stopstart", label: W("Стоп-старт"), over: W("11 / Перевірки"), title: W("Стоп-старт"), back: W("Повернутися до стоп-старту"), ready: true },
  {
    id: "misfire",
    label: W("Пропуски запалювання"),
    over: W("12 / Перевірки"),
    title: W("Пропуски запалювання"),
    back: W("Повернутися до пропусків запалювання"),
    ready: true,
  },
  { id: "gearbox", label: W("Коробка передач"), over: W("13 / Перевірки"), title: W("Коробка передач"), back: W("Повернутися до коробки передач"), ready: true },
  { id: "fueltrim", label: W("Паливна суміш"), over: W("14 / Перевірки"), title: W("Паливна суміш"), back: W("Повернутися до паливної суміші"), ready: true },
  { id: "adblue", label: W("AdBlue"), over: W("15 / Перевірки"), title: W("AdBlue"), back: W("Повернутися до AdBlue"), ready: true },
];
/** What is looked at of a car, in the menu's order: a page's keys turn to the ones beside it. */
export const CAR_PAGES: readonly PageName[] = [...WORKSPACE, ...CHECKS];
/** The digital model in place of a car (the owner, 2026-12-28): a line of its own at the menu's foot, beside no page of a car's. */
export const MODEL: PageName = {
  id: "model",
  label: W("Цифрова модель"),
  over: W("16 / Без авто"),
  title: W("Цифрова модель"),
  back: W("Повернутися до цифрової моделі"),
  ready: true,
};
export const PAGES: readonly PageName[] = [...CAR_PAGES, MODEL];

/** The checks made with the car in hand while their page is open, one car having them and another not (ADR-0055 to ADR-0059). */
const TRIALS = ["stopstart", "misfire", "gearbox", "fueltrim", "adblue"] as const;
export type TrialPage = (typeof TRIALS)[number];
export const isTrialPage = (page: Place): page is TrialPage => (TRIALS as readonly string[]).includes(page);

/**
 * What one block alone remembers, each a view beside the mileage on the page of what the car remembers: the crashes, of the
 * airbags' block (ADR-0060), and what set the alarm off, of the body's (ADR-0065). It is asked for when its view is opened, and
 * not every car has it.
 */
export const MEMORIES = ["crashes", "alarm"] as const;
export type Memory = (typeof MEMORIES)[number];
export const isMemory = (place: Place): place is Memory => (MEMORIES as readonly string[]).includes(place);
const MEMORY_NAMES: Record<Memory, string> = { crashes: W("Аварії"), alarm: W("Сигналізація") };

/**
 * What may be asked for and has steps of its own before it: a page, or one of the memories beside the mileage; or the sessions
 * of the car in hand, "own", where those of every car stand open without one (ADR-0049, Professional).
 */
export type Place = PageId | Memory | "own";
/** What is made with the car in hand, and one car has it and another not. */
export type Made = TrialPage | Memory;
export const isMade = (place: Place): place is Made => isMemory(place) || isTrialPage(place);
/** The page it is, or is a view of. */
export const pageOfPlace = (place: Place): PageId => (isMemory(place) ? "mileage" : place === "own" ? "sessions" : place);
export const nameOfPlace = (place: Place): string => T(isMemory(place) ? MEMORY_NAMES[place] : (PAGES.find((one) => one.id === pageOfPlace(place))?.label ?? ""));
