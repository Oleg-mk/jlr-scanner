import type { AlarmCause, AlarmEvent, AlarmMemory, AlarmMemoryRead, AlarmMemorySnapshot, AlarmSwitch, CarSide } from "./contracts.generated";
import { listed } from "./sayings";
import type { Figures } from "./sessionsView";
import { howOften, NONE, NOTHING, unbroken, type Fact, type Order, type Tile, type Todo } from "./trialView";
import { counts, day, dayShort, raised, T, W } from "./words";

/** What «Сигналізація» says of the times the body's block remembers (ADR-0065). */

type Seen = AlarmMemorySnapshot | "failed" | null;

/** What the reading has come to: the page is one of these. */
type Came = "reading" | "failed" | "silent" | "notnow" | "refused" | "unclear" | "none" | "times";

const WITHOUT: Record<AlarmMemoryRead, Exclude<Came, "reading" | "failed" | "times">> = {
  WAITING: "silent",
  NO_ANSWER: "silent",
  NOT_NOW: "notnow",
  REFUSED: "refused",
  NOT_UNDERSTOOD: "unclear",
  READ: "none",
};
const cameOf = ({ read, events }: AlarmMemory): Came => (events.length > 0 ? "times" : WITHOUT[read]);
/** Nothing is asked of a block without a cable: that snapshot has not even begun. */
const stateOf = (seen: Seen): Came =>
  seen === "failed" || seen?.state === "IDLE" ? "failed" : seen === null || seen.state === "RUNNING" ? "reading" : cameOf(seen.told);

/** The car left while its block was being asked: what it had not said by then it has not answered. */
export const alarmUnanswered = (seen: Seen): Seen =>
  seen === null || seen === "failed" || seen.state !== "RUNNING"
    ? seen
    : { ...seen, state: "FINISHED", told: { ...seen.told, read: seen.told.read === "WAITING" ? "NO_ANSWER" : seen.told.read } };

/** What the history keeps is the last reading in which the block has said something: one it was silent to takes nothing from it. */
export const keptAlarm = (seen: Seen, before: AlarmMemory | null): AlarmMemory | null =>
  seen === null || seen === "failed" || ["reading", "failed", "silent", "notnow"].includes(stateOf(seen)) ? before : seen.told;

/** The block has told, and it was never set off. */
export const hasNone = (seen: Seen): boolean => stateOf(seen) === "none";

/** The newest first; none before the whole of the block's memory is here. */
const eventsOf = (seen: Seen): readonly AlarmEvent[] => (seen === null || seen === "failed" || seen.state === "RUNNING" ? [] : seen.told.events);

// ------------------------------------------------------------------ what set it off

/** A thing of the car to look at: a door goes with its lock, and all of the tailgate is one. */
export type Thing =
  | "DRIVER"
  | "PASSENGER"
  | "REAR_LEFT"
  | "REAR_RIGHT"
  | "REAR_DRIVER"
  | "REAR_PASSENGER"
  | "BONNET"
  | "TAILGATE"
  | "ROOF"
  | "CABIN"
  | "TILT"
  | "START"
  | "MODULE"
  | "PANIC"
  | "UNKNOWN";
const THINGS: Record<Thing, string> = {
  DRIVER: W("двері водія"),
  PASSENGER: W("двері пасажира"),
  REAR_LEFT: W("задні ліві двері"),
  REAR_RIGHT: W("задні праві двері"),
  REAR_DRIVER: W("задні двері з боку водія"),
  REAR_PASSENGER: W("задні двері з боку пасажира"),
  BONNET: W("капот"),
  TAILGATE: W("багажник"),
  ROOF: W("складний дах"),
  CABIN: W("рух у салоні"),
  TILT: W("нахил авто"),
  START: W("спроба запуску"),
  MODULE: W("від’єднано блок"),
  PANIC: W("кнопка тривоги"),
  UNKNOWN: W("невідома причина"),
};

interface Said {
  thing: Thing;
  /** Its own name, where that is not the thing's. */
  name?: string;
  /** What the block took for so, of what opens. */
  took?: string;
}
const CAUSES: Record<AlarmCause, Said> = {
  DRIVER_DOOR: { thing: "DRIVER", took: W("двері водія відчинено") },
  PASSENGER_DOOR: { thing: "PASSENGER", took: W("двері пасажира відчинено") },
  REAR_LEFT_DOOR: { thing: "REAR_LEFT", took: W("задні ліві двері відчинено") },
  REAR_RIGHT_DOOR: { thing: "REAR_RIGHT", took: W("задні праві двері відчинено") },
  DRIVER_LOCK: { thing: "DRIVER", name: W("Замок дверей водія"), took: W("двері водія відімкнено") },
  PASSENGER_LOCK: { thing: "PASSENGER", name: W("Замок дверей пасажира"), took: W("двері пасажира відімкнено") },
  REAR_LEFT_LOCK: { thing: "REAR_LEFT", name: W("Замок задніх лівих дверей"), took: W("задні ліві двері відімкнено") },
  REAR_RIGHT_LOCK: { thing: "REAR_RIGHT", name: W("Замок задніх правих дверей"), took: W("задні праві двері відімкнено") },
  REAR_DRIVER_LOCK: { thing: "REAR_DRIVER", name: W("Замок задніх дверей з боку водія"), took: W("задні двері з боку водія відімкнено") },
  REAR_PASSENGER_LOCK: { thing: "REAR_PASSENGER", name: W("Замок задніх дверей з боку пасажира"), took: W("задні двері з боку пасажира відімкнено") },
  BONNET: { thing: "BONNET", took: W("капот відчинено") },
  TAILGATE: { thing: "TAILGATE", took: W("багажник відчинено") },
  TAILGATE_GLASS: { thing: "TAILGATE", name: W("Скло багажника"), took: W("скло багажника відчинено") },
  LOWER_TAILGATE: { thing: "TAILGATE", name: W("Нижня стулка багажника"), took: W("нижню стулку багажника відчинено") },
  ROOF: { thing: "ROOF", took: W("складний дах відчинено") },
  CABIN: { thing: "CABIN" },
  TILT: { thing: "TILT" },
  START: { thing: "START" },
  MODULE: { thing: "MODULE" },
  PANIC: { thing: "PANIC" },
};
const isLock = (cause: AlarmCause): boolean => cause.endsWith("_LOCK");

export const thingName = (thing: Thing): string => T(THINGS[thing]);
/** As a line of its own. */
export function causeName(cause: AlarmCause): string {
  const { thing, name } = CAUSES[cause];
  return name === undefined ? raised(thingName(thing)) : T(name);
}
const eventName = ({ cause, number }: AlarmEvent): string => (cause === null ? T("Невідома причина №{n}", { n: number }) : causeName(cause));

/** A lock at the back told by the driver's side is that of the left door or the right one, where that side is known. */
function thingOf({ cause }: AlarmEvent, driver: CarSide | null): Thing {
  const thing = cause === null ? "UNKNOWN" : CAUSES[cause].thing;
  if (driver === null || (thing !== "REAR_DRIVER" && thing !== "REAR_PASSENGER")) return thing;
  return (thing === "REAR_DRIVER") === (driver === "LEFT") ? "REAR_LEFT" : "REAR_RIGHT";
}

export interface Often {
  thing: Thing;
  /** Its own times, the newest first. */
  times: readonly AlarmEvent[];
}
/** The times by what set them off: the most frequent first, and of two alike the one that was last. */
function thingsOf(events: readonly AlarmEvent[], driver: CarSide | null): Often[] {
  const things = new Map<Thing, AlarmEvent[]>();
  for (const event of events) {
    const thing = thingOf(event, driver);
    things.set(thing, [...(things.get(thing) ?? []), event]);
  }
  return [...things].map(([thing, times]) => ({ thing, times })).sort((a, b) => b.times.length - a.times.length);
}
/** Those with the most times: one as a rule, and where no thing stands out, several. */
const mostOf = (things: readonly Often[]): Often[] => things.filter(({ times }) => times.length === things[0].times.length);

export const oftenOf = (seen: Seen): Often[] => (seen === null || seen === "failed" ? [] : thingsOf(eventsOf(seen), seen.told.driver));

// ------------------------------------------------------------------ when

/** "2026-12-21" is a day of the car's own clock, whatever the clock here. */
function dateOf({ day: written }: AlarmEvent): Date | null {
  if (written === null) return null;
  const [year, month, date] = written.split("-").map(Number);
  return new Date(year, month - 1, date);
}
/** To the second; none where a part of it is not known. */
function momentOf(event: AlarmEvent): Date | null {
  const date = dateOf(event);
  if (date === null || event.time === null || event.halfDay) return null;
  const [hours, minutes, seconds] = event.time.split(":").map(Number);
  return new Date(date.getFullYear(), date.getMonth(), date.getDate(), hours, minutes, seconds);
}
const hourText = ({ time }: AlarmEvent): string => time?.slice(0, 5) ?? NONE;
const dayText = (event: AlarmEvent): string | null => {
  const date = dateOf(event);
  return date === null ? null : unbroken(day(date));
};

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
/** All of them between one evening and the morning after it. */
function isOneNight(times: readonly AlarmEvent[]): boolean {
  const moments = times.map(momentOf).filter((one) => one !== null);
  if (times.length < 2 || moments.length < times.length) return false;
  const evenings = new Set(moments.map((one) => new Date(one.getTime() - 12 * HOUR).toDateString()));
  return evenings.size === 1 && moments.every((one) => one.getHours() >= 20 || one.getHours() < 9);
}

/** Within what time they all were. */
function spanOf(events: readonly AlarmEvent[], hasDays: boolean): Pick<Tile, "figure" | "words"> {
  if (!hasDays) return { figure: NONE, words: T("день не записано") };
  if (events.length === 1) return { figure: NONE, words: T("лише одне спрацювання") };
  const [last, first] = [events[0], events[events.length - 1]].map(momentOf);
  const span = last === null || first === null ? -1 : last.getTime() - first.getTime();
  if (span < 0) return { figure: NONE, words: T("з дат не видно") };
  const days = Math.round(span / (24 * HOUR));
  const figure =
    span < HOUR
      ? T("{n} хв", { n: Math.max(1, Math.round(span / MINUTE)) })
      : span < 48 * HOUR
        ? T("{n} год", { n: Math.round(span / HOUR) })
        : `${days} ${counts(days, "день", "дні", "днів")}`;
  return { figure: unbroken(figure), words: T("усі {n}", { n: events.length }) };
}

// ------------------------------------------------------------------ the four numbers over the page

export function tilesOfAlarm(seen: Seen): Tile[] {
  const came = stateOf(seen);
  const events = eventsOf(seen);
  const [number, last, most, span] = [T("Спрацювання"), T("Останнє"), T("Найчастіше"), T("За який час")];
  if (seen === null || seen === "failed" || events.length === 0) {
    const words = came === "none" ? T("не було") : came === "reading" ? T("зчитую") : came === "unclear" ? T("пам’ять не зрозуміла") : T("не прочитано");
    return [
      { title: number, figure: came === "none" ? "0" : NONE, words: came === "none" ? T("жодного в пам’яті") : words },
      ...[last, most, span].map((title) => ({ title, figure: NONE, words })),
    ];
  }
  const { remembers, hasDays } = seen.told;
  const leaders = mostOf(oftenOf(seen));
  return [
    { title: number, figure: String(events.length), words: T("пам’ятає не більше {n}", { n: remembers }) },
    { title: last, figure: hourText(events[0]), words: dayText(events[0]) ?? T("день не записано") },
    leaders.length > 2
      ? { title: most, figure: NONE, words: T("причини різні") }
      : { title: most, figure: T("{a} з {n}", { a: leaders[0].times.length, n: events.length }), words: listed(leaders.map(({ thing }) => thingName(thing))) },
    { title: span, ...spanOf(events, hasDays) },
  ];
}

// ------------------------------------------------------------------ the list

export interface AlarmRow {
  /** Said at the first of a day; empty at the others of it. */
  day: string;
  hour: string;
  words: string;
  /** Of the one thing that set it off the most. */
  isMost: boolean;
}
export interface AlarmList {
  title: string;
  note: string;
  hasDays: boolean;
  rows: AlarmRow[];
}
export function listOfAlarm(seen: Seen): AlarmList | null {
  const events = eventsOf(seen);
  if (seen === null || seen === "failed" || events.length === 0) return null;
  const { remembers, hasDays, driver } = seen.told;
  const leaders = mostOf(oftenOf(seen));
  const days = events.map((event) => dayText(event) ?? NONE);
  const note = [
    T("найновіше вгорі"),
    hasDays ? null : T("день не записано"),
    // Its clock has twelve hours, and does not say which half of the day it was.
    events.some(({ halfDay }) => halfDay) ? T("ранок чи вечір, не видно") : null,
  ];
  return {
    title: events.length === remembers ? T("Останні {n}", { n: remembers }) : T("Усі спрацювання"),
    note: note.filter((one) => one !== null).join(", "),
    hasDays,
    rows: events.map((event, at) => ({
      day: at > 0 && days[at] === days[at - 1] ? "" : days[at],
      hour: hourText(event),
      words: eventName(event),
      isMost: leaders.length === 1 && thingOf(event, driver) === leaders[0].thing,
    })),
  };
}

// ------------------------------------------------------------------ what else its block says

/** Both stand there from the start: what is not known yet is being read. */
export function factsOfAlarm(seen: Seen): readonly [memory: Fact, held: Fact] {
  const came = stateOf(seen);
  const faults = seen === null || seen === "failed" ? null : seen.told.faults;
  const hasDays = seen !== null && seen !== "failed" && seen.told.hasDays;
  const memory = (): Fact => {
    if (came === "times") return { mark: "WAITING", words: T("Час — за годинником авто"), note: hasDays ? T("якщо він збитий, дата й година теж") : T("якщо він збитий, година теж") };
    if (came === "none") return { mark: "GOOD", words: T("Блок кузова відповів"), note: T("його пам’ять порожня") };
    return { mark: "WAITING", words: T("Пам’ять блока кузова"), note: came === "reading" ? T("зчитую…") : T("не прочитано") };
  };
  const held = (): Fact => {
    if (faults === null) return { mark: "WAITING", words: T("Коди в блоці кузова"), note: came === "reading" ? T("зчитую…") : T("блок не каже") };
    if (faults === 0) return { mark: "GOOD", words: T("Кодів у блоці кузова немає"), note: null };
    return { mark: "BAD", words: T("Кодів у блоці кузова: {n}", { n: faults }), note: T("вони серед несправностей") };
  };
  return [memory(), held()];
}

// ------------------------------------------------------------------ what it means, and what to look at

const TIMES = [W("один раз"), W("двічі"), W("тричі"), W("чотири рази"), W("п’ять разів"), W("шість разів"), W("сім разів"), W("вісім разів")];
const timesText = (count: number): string => (count <= TIMES.length ? T(TIMES[count - 1]) : howOften(count));
/** At the head of a sentence: «Сім разів за одну ніч». */
const howManyTimes = ({ times }: Often): string => {
  const said = raised(timesText(times.length));
  return isOneNight(times) ? T("{times} за одну ніч", { times: said }) : said;
};

const MOTION: readonly Thing[] = ["CABIN", "TILT"];
const OPENS: readonly Thing[] = ["DRIVER", "PASSENGER", "REAR_LEFT", "REAR_RIGHT", "REAR_DRIVER", "REAR_PASSENGER", "BONNET", "TAILGATE", "ROOF"];

/** What its own sensor is to be looked at for: the most frequent cause of the thing that stands out, where this car shows that live. */
export function sensorOf(seen: Seen): AlarmSwitch | null {
  if (seen === null || seen === "failed") return null;
  const leaders = mostOf(oftenOf(seen));
  const cause = leaders.length === 1 ? causeOf(leaders[0]) : null;
  return seen.switches.find((one) => one.cause === cause) ?? null;
}
/** Of a thing's several causes the one that was there the most. */
function causeOf({ times }: Often): AlarmCause | null {
  const often = (event: AlarmEvent) => times.filter(({ cause }) => cause === event.cause).length;
  return times.reduce((most, one) => (often(one) > often(most) ? one : most)).cause;
}

const result = (more: Partial<Order>): Order => ({ ...NOTHING, head: T("Підсумок"), ...more });
const toCheck = (steps: string[], more: Partial<Todo> = {}): Todo => ({ title: T("Що перевірити"), text: null, steps, page: "cause", ...more });

export function orderOfAlarm(seen: Seen): Order {
  const came = stateOf(seen);
  if (came === "reading") return result({ big: T("Читаю пам’ять блока кузова"), text: T("Це кілька секунд. Запалювання не вимикайте.") });
  if (came === "failed" || seen === null || seen === "failed") {
    return result({ big: T("Прочитати не вдалося"), text: T("Перевірте кабель і запалювання та натисніть «Повторити».") });
  }
  if (came === "silent") return result({ big: T("Блок кузова не відповів"), text: T("Увімкніть запалювання і натисніть «Повторити».") });
  if (came === "notnow") {
    return result({ big: T("Блок відповів: не зараз"), text: T("Пам’ять у нього є, але зараз він її не показує. Увімкніть запалювання і натисніть «Повторити».") });
  }
  if (came === "refused") return result({ big: T("Блок пам’яті не дає"), text: T("На запит він відповів відмовою. Що вмикало сигналізацію, звідси не видно.") });
  if (came === "unclear") {
    return result({
      big: T("Пам’ять не зрозуміла"),
      text: T("Блок кузова відповів, але не так, як мало бути в цього авто."),
      todo: [{ title: T("Допоможіть її розібрати"), text: T("Відкрийте звіт, збережіть файл сесії й надішліть його нам."), steps: [], page: null, hasReport: true }],
    });
  }
  if (came === "none") {
    return result({
      big: T("Не спрацьовувала"),
      text: T("У пам’яті блока кузова немає жодного разу."),
      todo: [{ title: T("Чи можна цьому вірити?"), text: T("Порожньо буде й тоді, коли пам’ять стерли або блок замінили."), steps: [], page: "cause" }],
    });
  }
  const things = oftenOf(seen);
  const leaders = mostOf(things);
  // A car that rocks is felt by both of its sensors of motion: they say one thing.
  if (leaders.length > 1 && !leaders.every(({ thing }) => MOTION.includes(thing))) {
    return result({
      big: T("Причини різні"),
      text: T("Жодна не повторюється частіше за інші."),
      todo: [toCheck([T("Чи зачинені двері, капот і багажник."), T("Чи не рухається щось у салоні."), T("Чи не пише про щось панель приладів.")])],
    });
  }
  return result({ big: raised(thingName(things[0].thing)), ...meaningOf(things, sensorOf(seen)) });
}

/** The thing that stands out, in a few sentences, and what to look at because of it. */
function meaningOf(things: readonly Often[], sensor: AlarmSwitch | null): Pick<Order, "text" | "todo"> {
  const [first] = things;
  const times = howManyTimes(first);
  const of = (thing: Thing): number => things.find((one) => one.thing === thing)?.times.length ?? 0;
  const { thing } = first;
  if (MOTION.includes(thing)) {
    const [moved, rocked] = [of("CABIN"), of("TILT")];
    const isCabin = thing === "CABIN";
    const text = [
      isCabin ? T("{times} датчик помітив рух у салоні.", { times }) : T("{times} датчик помітив, що авто хитнулося.", { times }),
      isCabin && rocked > 0 ? T("Ще {times} авто хитнулося.", { times: timesText(rocked) }) : null,
      !isCabin && moved > 0 ? T("Ще {times} помічено рух у салоні.", { times: timesText(moved) }) : null,
      things.some((one) => OPENS.includes(one.thing)) ? null : T("Двері, капот і багажник ні при чому."),
    ];
    const isRocked = T("Чи не хитають авто вітер або вантажівки.");
    const steps = moved > 0 ? [T("Чи не гойдається щось на дзеркалі."), T("Чи зачинені вікна й люк."), isRocked] : [isRocked, T("Чи не піднімали й не буксирували авто.")];
    return { text: text.filter((one) => one !== null).join(" "), todo: [toCheck(steps)] };
  }
  if (thing === "START") {
    return { text: T("{times} блок помітив спробу запустити двигун.", { times }), todo: [toCheck([T("Хто мав ключ від авто."), T("Чи знімали авто з охорони перед запуском.")])] };
  }
  if (thing === "MODULE") {
    return { text: T("{times} блок помітив, що від’єднали інший блок.", { times }), todo: [toCheck([T("Чи не від’єднували акумулятор."), T("Роз’єми сирени й датчиків сигналізації.")])] };
  }
  if (thing === "PANIC") {
    return { text: T("{times} натиснули кнопку тривоги на ключі.", { times }), todo: [toCheck([T("Чи не тиснуть її випадково, у кишені чи в сумці.")])] };
  }
  const cause = causeOf(first);
  const took = cause === null ? undefined : CAUSES[cause].took;
  if (cause === null || took === undefined) {
    return {
      text: T("Блок записав причину, якої DX не знає."),
      todo: [{ title: T("Допоможіть її розібрати"), text: T("Відкрийте звіт, збережіть файл сесії й надішліть його нам."), steps: [], page: null, hasReport: true }],
    };
  }
  const text = T("{times} блок вирішив, що {state}. Якщо це не так, помиляється датчик.", { times, state: T(took) });
  if (isLock(cause)) return { text, todo: [toCheck([T("Чи замикаються двері до кінця."), T("Замок, його датчик і дроти до нього.")])] };
  const steps = [T("Чи зачиняється до кінця."), T("Чи пише про це панель приладів.")];
  return {
    text,
    todo: [
      sensor === null
        ? toCheck([...steps, T("Датчик і дроти до нього.")])
        : toCheck([...steps, T("Чи бачить датчик, що зачинено.")], { page: null, start: { words: T("Дивитися наживо"), isMain: false } }),
    ],
  };
}

// ------------------------------------------------------------------ what the history and the report say of it

/** What the block has told, in a line. */
export function endOfAlarm(kept: AlarmMemory | null): string | null {
  if (kept === null) return null;
  const came = cameOf(kept);
  if (came === "silent" || came === "notnow") return null;
  if (came === "none") return T("жодного спрацювання в пам’яті");
  if (came !== "times") return came === "unclear" ? T("пам’ять не зрозуміла") : T("блок пам’яті не дає");
  const { events, driver } = kept;
  const leaders = mostOf(thingsOf(events, driver));
  const what = listed(leaders.map(({ thing }) => thingName(thing)));
  const told =
    events.length === 1 ? [what, shortOf(events[0])] : [leaders.length > 2 ? T("причини різні") : T("найчастіше {what}", { what }), T("останнє {when}", { when: shortOf(events[0]) })];
  return `${events.length} ${counts(events.length, "спрацювання", "спрацювання", "спрацювань")}: ${told.join(", ")}`;
}
/** 21.12.2026 05:47: where there is little room. */
function shortOf(event: AlarmEvent): string {
  const date = dateOf(event);
  return [date === null ? null : dayShort(date), hourText(event)].filter((one) => one !== null).join(" ");
}

/** Every time in a line of its own, for the report. */
export const figuresOfAlarm = (kept: AlarmMemory | null): Figures | undefined =>
  kept === null || kept.events.length === 0
    ? undefined
    : { head: [T("Коли"), T("Що вмикало")], lines: kept.events.map((event) => [unbroken(shortOf(event)), eventName(event)]) };
