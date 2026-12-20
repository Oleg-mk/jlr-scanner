import { W } from "./words";

export type PageId = "overview" | "faults" | "network" | "live" | "tests" | "configuration" | "sessions" | "mileage" | "battery";

export interface PageName {
  id: PageId;
  /** In the menu. */
  label: string;
  /** Over the page's name, and the name. */
  over: string;
  title: string;
  /** Connected to the core; the others say that they are in work. */
  ready: boolean;
}

export const WORKSPACE: readonly PageName[] = [
  { id: "overview", label: W("Огляд"), over: W("01 / Стан автомобіля"), title: W("Огляд систем"), ready: true },
  { id: "faults", label: W("Несправності"), over: W("02 / Несправності"), title: W("Коди несправностей"), ready: true },
  { id: "network", label: W("Модулі / мережа"), over: W("03 / Блоки"), title: W("Мережа автомобіля"), ready: true },
  { id: "live", label: W("Поточні дані"), over: W("04 / Поточні дані"), title: W("Поточні параметри"), ready: false },
  { id: "tests", label: W("Тести та сервіс"), over: W("05 / Тести та сервіс"), title: W("Тести та сервіс"), ready: false },
  { id: "configuration", label: W("Конфігурація"), over: W("06 / Конфігурація"), title: W("Конфігурація і програми блоків"), ready: false },
  { id: "sessions", label: W("Історія сесій"), over: W("07 / Історія"), title: W("Історія сесій"), ready: false },
];
export const CHECKS: readonly PageName[] = [
  { id: "mileage", label: W("Пробіг по блоках"), over: W("08 / Перевірки"), title: W("Пробіг по блоках"), ready: false },
  { id: "battery", label: W("Акумулятор"), over: W("09 / Перевірки"), title: W("Акумулятор"), ready: false },
];
export const PAGES: readonly PageName[] = [...WORKSPACE, ...CHECKS];
