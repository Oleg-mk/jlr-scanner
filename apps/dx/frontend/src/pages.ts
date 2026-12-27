import { W } from "./words";

export type PageId = "overview" | "faults" | "cause" | "network" | "live" | "tests" | "configuration" | "sessions" | "mileage" | "battery";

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
  { id: "mileage", label: W("Пробіг по блоках"), over: W("09 / Перевірки"), title: W("Пробіг по блоках"), back: W("Повернутися до пробігу"), ready: true },
  { id: "battery", label: W("Акумулятор"), over: W("10 / Перевірки"), title: W("Акумулятор"), back: W("Повернутися до акумулятора"), ready: true },
];
export const PAGES: readonly PageName[] = [...WORKSPACE, ...CHECKS];
