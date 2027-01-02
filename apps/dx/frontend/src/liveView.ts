import type {
  AlarmSwitch,
  BeyondSnapshot,
  LiveReadEntryRequest,
  LiveReadEntryStatus,
  LiveReadValue,
  ModuleLiveList,
  ModuleSurveyEntry,
  ReadableIdentifierSummary,
} from "./contracts.generated";
import { plainIdentifier } from "./monitor";
import { fixed, language, said, T, type Language, type Wording } from "./words";

/**
 * «Поточні дані» (ADR-0022): the core reads a set of a block's identifiers again and
 * again; the page is the prototype's. The table is the master view, and the tiles,
 * the dials and the chart are marks on its rows, so nothing is listed twice.
 */

/** At most sixteen parameters at once, and four marked for the tiles and four for the chart. */
export const MOST = 16;
export const MARKS = 4;
/** The chart shows the last minute. */
export const WINDOW = 60;

/** One parameter of one block: an identifier, and SDD's English name, which is its identity. */
export interface Offer {
  key: string;
  block: string;
  identifier: string;
  name: string;
  /** SDD's unit code (`kph`), or none. */
  unit: string | null;
  /** SDD's own names in its other languages, by SDD's code (`rus`). */
  texts: Record<string, string>;
}

export const keyOf = (block: string, identifier: string, name: string): string => `${block}|${identifier}|${name}`;

export function partsOf(key: string): { block: string; identifier: string; name: string } {
  const [block, identifier, ...name] = key.split("|");
  return { block, identifier, name: name.join("|") };
}

/** A block's parameters from its identifiers, each once; what says what the block is - a text, the configuration - is not watched. */
export function offersOf(block: string, summaries: readonly ReadableIdentifierSummary[]): Offer[] {
  const out = new Map<string, Offer>();
  for (const summary of summaries) {
    if (summary.passport === true) continue;
    summary.parameters.forEach((name, index) => {
      const key = keyOf(block, summary.identifier, name);
      if (out.has(key)) return;
      const texts: Record<string, string> = {};
      for (const [code, list] of Object.entries(summary.parameterTexts ?? {})) {
        if (list[index] !== undefined) texts[code] = list[index];
      }
      const unit = summary.units?.[index] ?? "";
      out.set(key, { key, block, identifier: summary.identifier, name, unit: unit === "" ? null : unit, texts });
    });
  }
  return [...out.values()];
}

/** What may be read of each block on this car, by SDD's live list as well, and what of it goes with its codes (ADR-0061); by the block. */
export type Lists = ReadonlyMap<string, ModuleLiveList>;

/** The blocks that answered, each with all that may be read of it. */
export const widened = (answered: readonly ModuleSurveyEntry[], lists: Lists | null): ModuleSurveyEntry[] =>
  answered.map((entry) => {
    const list = lists?.get(entry.ecuFamily);
    return list === undefined ? entry : { ...entry, readableIdentifiers: list.identifiers };
  });

/** A code of a block as the page of faults has it: `P0087-00`. */
export interface CodeAt {
  block: string;
  code: string;
}
/** What the values that stand in place of the usual ones are of: a code of a block, or the sensor behind a cause of the alarm (ADR-0065). */
export type Subject = CodeAt | AlarmSwitch;
export const isSensor = (of: Subject): of is AlarmSwitch => "cause" in of;

export interface CodeValue extends Offer {
  /** A quantity or a count, and not one of a few states. */
  isMeasured: boolean;
}

/** What SDD looks at live where a block keeps this code, of the blocks that answered: what is measured first. Its lists name no failure type. */
export function valuesOf(lists: Lists | null, of: Subject): CodeValue[] {
  const told = isSensor(of) ? [of.value] : (lists?.get(of.block)?.codes.find((one) => one.code === of.code.split("-")[0])?.values ?? []);
  return told.flatMap(({ ecuFamily, identifier, parameter, isMeasured }) => {
    const summary = lists?.get(ecuFamily)?.identifiers.find((one) => one.identifier === identifier);
    const offer = summary && offersOf(ecuFamily, [summary]).find((one) => one.name === parameter);
    return offer === undefined ? [] : [{ ...offer, isMeasured }];
  });
}

/** What a block knows beyond its list, as the core last told of it (ADR-0064); or that it could not be asked. */
export type Beyond = BeyondSnapshot | "failed";

/** One thing a block has answered beyond its list, with what it said. */
export interface Found extends Offer {
  value: Reading;
}
export const foundOf = (block: string, told: Beyond | undefined): Found[] =>
  told === undefined || told === "failed"
    ? []
    : told.answers.flatMap(({ identifier, values }) =>
        offersOf(block, [identifier]).flatMap((offer) => {
          const value = values.find((one) => one.name === offer.name);
          return value === undefined ? [] : [{ ...offer, value }];
        }),
      );

/** One that is being asked is asked no further: what it has answered stays. */
export const askedNoFurther = (told: Beyond, ended: NonNullable<BeyondSnapshot["ended"]>): Beyond =>
  told === "failed" || told.state !== "RUNNING" ? told : { ...told, state: "FINISHED", ended };

/** What SDD names for this car first, then what it names for the block type alone. */
export function blockOffers(entry: ModuleSurveyEntry): { own: Offer[]; type: Offer[] } {
  const by = (kind: string) => entry.readableIdentifiers.filter((summary) => (summary.qualification ?? "module") === kind);
  return { own: offersOf(entry.ecuFamily, by("vehicle")), type: offersOf(entry.ecuFamily, by("module")) };
}

/** The blocks whose parameters are offered: they answered the check, and the data lists something they measure. */
export const readableOf = (answered: readonly ModuleSurveyEntry[]): ModuleSurveyEntry[] =>
  answered.filter((entry) => {
    const offers = blockOffers(entry);
    return offers.own.length + offers.type.length > 0;
  });

/** What is asked for a parameter: its block's identifier, with all the others that stand in the same one. */
const askedFor = (key: string): string => {
  const { block, identifier } = partsOf(key);
  return `${block}|${identifier}`;
};

/** As many of them, in their order, as one reading takes: sixteen identifiers. */
export function atOnce(keys: readonly string[]): string[] {
  const asked = new Set<string>();
  return keys.filter((key) => {
    if (asked.size < MOST) asked.add(askedFor(key));
    return asked.has(askedFor(key));
  });
}

/** The run's requests: one a block and an identifier, in the order chosen. */
export function entriesOf(set: readonly string[]): LiveReadEntryRequest[] {
  const seen = new Set<string>();
  const out: LiveReadEntryRequest[] = [];
  for (const key of set) {
    const { block, identifier } = partsOf(key);
    const one = `${block}|${identifier}`;
    if (seen.has(one)) continue;
    seen.add(one);
    out.push({ ecuFamily: block, identifier });
  }
  return out;
}

/** What the run has made of one parameter: its last reading, the last minute of numbers, the smallest and largest since it was chosen. */
export interface Kept {
  value: LiveReadValue | null;
  /** [seconds of reading, number], the last minute. */
  hist: Array<[number, number]>;
  min: number | null;
  max: number | null;
}

/** What is watched: the parameters, and which of them have a tile and a line. */
export interface Watched {
  set: string[];
  tiles: string[];
  chart: string[];
}

export interface LiveState extends Watched {
  /** The car the set was made for. */
  car: string;
  /** What the values are of where they stand in place of the usual ones, and those: they are back when it is put away. */
  subject: { of: Subject; usual: Watched } | null;
  /** The two dials' parameters: they read while their rows are in the set. */
  dial: { speed: string | null; rpm: string | null };
  /** The person has not stopped the reading. */
  run: boolean;
  /** It stopped by itself: at ten minutes, every block refusing what it was asked, the cable gone. */
  halt: "cap" | "refused" | "lost" | null;
  /** Seconds of reading: they stand while nothing is read. */
  t: number;
  roundMs: number | null;
  kept: Record<string, Kept>;
  entries: LiveReadEntryStatus[];
  /** The block offered beside when the page opens. */
  first: string | null;
}

const DIALS = { speed: "vehicle speed", rpm: "engine speed" } as const;
const TILES = ["engine coolant temperature", "calculated load value", "control module voltage"];
export const ENGINE_BLOCKS = ["PCM", "ECM"];

/**
 * What the page opens with (the prototype's): from the engine block, the two speeds on
 * the dials and between them coolant, load and the block's voltage - each the parameter
 * SDD names for this car where it does, else the standard one (0xF4..) of SDD's general
 * list, never one SDD names for the block type alone: a block may well decline those
 * (ADR-0022, amended 2026-11-15). Nothing is drawn at opening.
 */
export function opening(car: string, answered: readonly ModuleSurveyEntry[], general: readonly ReadableIdentifierSummary[]): LiveState {
  const readable = readableOf(answered);
  const live: LiveState = {
    car,
    subject: null,
    set: [],
    tiles: [],
    chart: [],
    dial: { speed: null, rpm: null },
    run: true,
    halt: null,
    t: 0,
    roundMs: null,
    kept: {},
    entries: [],
    first: readable[0]?.ecuFamily ?? null,
  };
  const engine = ENGINE_BLOCKS.map((id) => readable.find((entry) => entry.ecuFamily === id)).find((entry) => entry !== undefined);
  if (engine === undefined) return live;
  const own = blockOffers(engine).own;
  const standard = offersOf(engine.ecuFamily, general).filter((offer) => offer.identifier.toUpperCase().startsWith("0XF4"));
  const pick = (want: string) =>
    own.find((offer) => offer.name.toLowerCase() === want) ?? standard.find((offer) => offer.name.toLowerCase() === want) ?? null;
  const add = (offer: Offer) => {
    if (!live.set.includes(offer.key)) live.set.push(offer.key);
    return offer.key;
  };
  const rpm = pick(DIALS.rpm);
  const speed = pick(DIALS.speed);
  if (rpm !== null) live.dial.rpm = add(rpm);
  if (speed !== null) live.dial.speed = add(speed);
  for (const want of TILES) {
    const offer = pick(want);
    if (offer !== null && live.tiles.length < MARKS) live.tiles.push(add(offer));
  }
  if (live.set.length > 0) live.first = engine.ecuFamily;
  return live;
}

/**
 * A code's own values in place of the usual ones (ADR-0061), read at once whatever stood still before: four of what is
 * measured on the tiles, and after them the engine's speed and the car's, by which the rest is judged. A sensor that is
 * tried by hand stands alone. `null` puts either away and brings the usual ones back.
 */
export function lookingAt(live: LiveState, of: Subject | null, values: readonly CodeValue[]): LiveState {
  const usual: Watched = live.subject?.usual ?? { set: live.set, tiles: live.tiles, chart: live.chart };
  const on: LiveState = { ...live, run: true, halt: null, entries: [] };
  if (of === null) return keeping({ ...on, ...usual, subject: null }, live);
  const isAlone = isSensor(of);
  const named = new Set(values.map((one) => one.name.toLowerCase()));
  const dials = [live.dial.rpm, live.dial.speed].filter((key): key is string => !isAlone && key !== null && !named.has(partsOf(key).name.toLowerCase()));
  const set = atOnce([...values.map((one) => one.key), ...dials]);
  const tiles = values.filter((one) => (isAlone || one.isMeasured) && set.includes(one.key)).slice(0, MARKS);
  return keeping({ ...on, subject: { of, usual }, set, tiles: tiles.map((one) => one.key), chart: [] }, live);
}

/** What was read of a parameter stays with it only while it is watched: a figure of another hour is not shown for one of now. */
const keeping = (next: LiveState, before: LiveState): LiveState => ({
  ...next,
  kept: Object.fromEntries(Object.entries(before.kept).filter(([key]) => before.set.includes(key) && next.set.includes(key))),
});

/** Whether one more may be watched: sixteen parameters, and with a code's own values as many as sixteen identifiers hold. */
export function roomFor({ set, subject }: Pick<LiveState, "set" | "subject">): (key: string) => boolean {
  const asked = new Set(set.map(askedFor));
  return (key) => (subject === null ? set.length < MOST : asked.size < MOST || asked.has(askedFor(key)));
}
/** How many identifiers more one reading takes. */
export const roomIn = (set: readonly string[]): number => MOST - new Set(set.map(askedFor)).size;

// ------------------------------------------------------------------ the table's rows

/** Rows under a name they have in common, or under none. */
export interface Section {
  title: string | null;
  rows: Array<{ key: string; name: string }>;
}

/** So many of one thing are gathered under its name. */
const GROUPED = 3;
const DASH = " — ";

/**
 * The rows in their order, and after them what comes `by the dozen` - a block's inputs, its reasons for a lesser mode,
 * what it has counted of every cylinder - each under the name of what they are of. The reasons are numbered in the name
 * itself: the number goes where nothing but it tells their first words apart, and stays where it is the row's own
 * ("Cylinder 1").
 */
export function sectionsOf(set: readonly string[], byTheDozen: ReadonlySet<string>, titles: Record<string, string>): Section[] {
  const split = (key: string): { of: string; own: string } | null => {
    const at = titles[key].indexOf(DASH);
    return at < 0 || !byTheDozen.has(key) ? null : { of: titles[key].slice(0, at), own: titles[key].slice(at + DASH.length) };
  };
  const plain = (words: string) => words.replace(/\s*\d+/, "");
  const gather = (nameOf: (words: string) => string): Map<string, string[]> => {
    const groups = new Map<string, string[]>();
    for (const key of set) {
      const parts = split(key);
      if (parts !== null) groups.set(nameOf(parts.of), [...(groups.get(nameOf(parts.of)) ?? []), key]);
    }
    return groups;
  };
  const loose = gather(plain);
  const isApart = (words: string) => {
    const own = (loose.get(plain(words)) ?? []).map((key) => split(key)?.own);
    return new Set(own).size === own.length;
  };
  const groups = gather((words) => (isApart(words) ? plain(words) : words));
  const under = new Map([...groups].filter(([, keys]) => keys.length >= GROUPED).flatMap(([title, keys]) => keys.map((key) => [key, title] as const)));
  const first: Section = { title: null, rows: [] };
  const sections = new Map<string, Section>();
  for (const key of set) {
    const title = under.get(key);
    if (title === undefined) first.rows.push({ key, name: titles[key] });
    else {
      const section = sections.get(title) ?? { title, rows: [] };
      const own = split(key)?.own ?? "";
      section.rows.push({ key, name: own.charAt(0).toUpperCase() + own.slice(1) });
      sections.set(title, section);
    }
  }
  return [first, ...sections.values()].filter((section) => section.rows.length > 0);
}

/**
 * What the tiles are called. Several in a row may begin with the same words ("Duty cycles - Tank sensor - Level 1"): of
 * names in three parts and more those go, so that what tells one from the next is read at once. The table has them whole.
 */
export function onTiles(keys: readonly string[], titles: Record<string, string>): Record<string, string> {
  const parts = keys.map((key) => titles[key].split(DASH)).filter((one) => one.length > 2);
  const brief = (title: string) => {
    const [first, ...rest] = title.split(DASH);
    const isShared = rest.length > 1 && parts.filter((one) => one[0] === first).length > 1;
    const own = rest.join(DASH);
    return isShared ? own.charAt(0).toUpperCase() + own.slice(1) : title;
  };
  return Object.fromEntries(keys.map((key) => [key, brief(titles[key])]));
}

// ------------------------------------------------------------------ names in our words

/** ProwlOne's names (ADR-0025), by SDD's code: English is the identity, and needs none. */
export type NameTables = Partial<Record<"ukr" | "rus", Record<string, string>>>;

type Rule = readonly [RegExp, string];
// The owner's words (the prototype's, 2026-12-08, «Так, роби»): no «модуль», ECU, DTC, RPM,
// «умовний» on a screen. A letter's edge is written out: JavaScript's \b knows no Cyrillic.
const EDGE = "(?![\\p{L}\\p{N}])";
const UK: readonly Rule[] = [
  [/\bRPM двигуна/g, "оберти двигуна"],
  [/\bRPM\b/g, "оберти"],
  [/\bECU\b/g, "блока"],
  [/^DTC зареєстровано/, "Код несправності зареєстровано"],
  [/для DTC (освітлення|самодіагностики)/g, "для кодів несправностей $1"],
  [/під час (?:спрацьовування|спрацювання) DTC/g, "під час появи коду несправності"],
  [/^Тип конфігураційного DTC$/, "Тип коду несправності конфігурації"],
  [/очищення DTC/g, "стирання кодів несправностей"],
  [/^Внутрішня відмова DTC/, "Код внутрішньої відмови"],
  [/\bDTC\b/g, "коду несправності"],
  [/Модульована аварійна програма/g, "Регульована аварійна програма"],
  [/Умовна електрична аварійна програма/g, "Електрична аварійна програма за умови"],
  [/Система умовного доступу/g, "Система доступу до платних каналів"],
  [/модулів/g, "блоків"],
  [/модулями/g, "блоками"],
  [/модулем/g, "блоком"],
  [/модуля/g, "блока"],
  [new RegExp(`модулі${EDGE}`, "gu"), "блоці"],
  [/Модуль/g, "Блок"],
  [/модуль/g, "блок"],
];
const EN: readonly Rule[] = [
  // Every block has it (0xDD02), and it is the block's own: SDD's help calls it so, its list spells ECU out as the engine's.
  [/^Main engine control module voltage supply$/, "Control module supply voltage"],
  [/lighting DTCs/g, "lighting fault codes"],
  [/most recent DTC clear/g, "most recent clear of fault codes"],
  [/when DTC /g, "when fault code "],
  [/\bDTCs\b/g, "fault codes"],
  [/\bDTC\b/g, "fault code"],
  [/\bECU unit\b/g, "module"],
  [/^ECU\b/, "Module"],
  [/\bECU\b/g, "module"],
  [/\s{2}-\s{2}/g, " — "],
];
const RU: readonly Rule[] = [
  [/\s{2}-\s{2}/g, " — "],
  [/\bRPM двигателя/g, "обороты двигателя"],
  [/Желаемые RPM/g, "Желаемые обороты"],
  [/\bRPM\b/g, "обороты"],
  [/\bECU\b/g, "блока"],
  [/^DTC зарегистрирован/, "Код неисправности зарегистрирован"],
  [/для DTC (освещения|самодиагностики)/g, "для кодов неисправностей $1"],
  [/при срабатывании DTC/g, "при появлении кода неисправности"],
  [/^Тип конфигурационного DTC$/, "Тип кода неисправности конфигурации"],
  [/очистки DTC/g, "стирания кодов неисправностей"],
  [/^Внутренний отказ DTC/, "Код внутреннего отказа"],
  [/\bDTC\b/g, "кода неисправности"],
  [/Модулированная аварийная программа/g, "Регулируемая аварийная программа"],
  [/Условная электрическая аварийная программа/g, "Электрическая аварийная программа по условию"],
  [/Система условного доступа/g, "Система доступа к платным каналам"],
  [/модулей/g, "блоков"],
  [/модулями/g, "блоками"],
  [/модулем/g, "блоком"],
  [/модуля/g, "блока"],
  [new RegExp(`модуле${EDGE}`, "gu"), "блоке"],
  [/Модуль/g, "Блок"],
  [/модуль/g, "блок"],
];
const reword = (rules: readonly Rule[], text: string): string => rules.reduce((out, [from, to]) => out.replace(from, to), text);

/** A parameter's name in the language chosen: ProwlOne's own, then SDD's, then SDD's English. */
export function parameterName(name: string, texts: Record<string, string>, tables: NameTables, lang: Language = language()): string {
  if (lang === "uk") {
    const ours = tables.ukr?.[name] ?? texts.ukr;
    return ours ? reword(UK, ours) : reword(EN, name);
  }
  if (lang === "ru") {
    const ours = tables.rus?.[name] ?? texts.rus;
    return ours ? reword(RU, ours) : reword(EN, name);
  }
  return reword(EN, name);
}

/**
 * Names shown together may be alike: one thing under two of a block's numbers, or read by
 * two blocks. Each then says its number, or its block where no column says it; a name that
 * stands alone says neither.
 */
export function titlesOf(keys: readonly string[], withBlock: boolean, nameOf: (key: string) => string): Record<string, string> {
  const groups = new Map<string, string[]>();
  for (const key of keys) {
    const words = nameOf(key);
    groups.set(words, [...(groups.get(words) ?? []), key]);
  }
  const out: Record<string, string> = {};
  for (const [words, group] of groups) {
    for (const key of group) {
      const { block, identifier } = partsOf(key);
      const another = withBlock && group.some((one) => partsOf(one).block !== block);
      const twice = group.filter((one) => partsOf(one).block === block).length > 1;
      out[key] =
        words + (another ? ` · ${block}` : "") + (twice ? ` · ${T("номер {n}", { n: plainIdentifier(identifier) })}` : "");
    }
  }
  return out;
}

// ------------------------------------------------------------------ values

// ProwlOne's unit symbols (units.ts), by SDD's code: Ukrainian, English, Russian.
const UNITS: Record<string, Wording> = {
  int: ["", "", ""],
  V: ["В", "V", "В"],
  A: ["А", "A", "А"],
  mA: ["мА", "mA", "мА"],
  uA: ["мкА", "µA", "мкА"],
  Ah: ["А·год", "A·h", "А·ч"],
  pct: ["%", "%", "%"],
  degC: ["°C", "°C", "°C"],
  degF: ["°F", "°F", "°F"],
  km: ["км", "km", "км"],
  m: ["м", "m", "м"],
  mm: ["мм", "mm", "мм"],
  kph: ["км/год", "km/h", "км/ч"],
  rpm: ["об/хв", "rpm", "об/мин"],
  s: ["с", "s", "с"],
  ms: ["мс", "ms", "мс"],
  mbar: ["мбар", "mbar", "мбар"],
  N: ["Н", "N", "Н"],
  Nm: ["Н·м", "N·m", "Н·м"],
  deg: ["°", "°", "°"],
  "deg/s": ["°/с", "°/s", "°/с"],
  "kg/h": ["кг/год", "kg/h", "кг/ч"],
  "g/s": ["г/с", "g/s", "г/с"],
  Pa: ["Па", "Pa", "Па"],
  kPa: ["кПа", "kPa", "кПа"],
  bar: ["бар", "bar", "бар"],
  Hz: ["Гц", "Hz", "Гц"],
  R: ["Ом", "Ω", "Ом"],
  "m/s^2": ["м/с²", "m/s²", "м/с²"],
  W: ["Вт", "W", "Вт"],
  g: ["г", "g", "г"],
  dB: ["дБ", "dB", "дБ"],
  "l/h": ["л/год", "l/h", "л/ч"],
  "mm/s": ["мм/с", "mm/s", "мм/с"],
  "cm^3": ["см³", "cm³", "см³"],
  L: ["л", "l", "л"],
  "kg/m^3": ["кг/м³", "kg/m³", "кг/м³"],
};

export const unitWord = (code: string | null | undefined): string =>
  code === null || code === undefined ? "" : UNITS[code] === undefined ? code : said(UNITS[code]);

// A state in our words where the prototype has them (its build_params.py); SDD's own otherwise.
const STATE_UK: Record<string, string> = {
  Running: "працює",
  "Ignition on": "запалювання ввімкнено",
  "Power mode OK.": "у нормі",
  Normal: "норма",
  "Operation mode": "робочий режим",
  No: "ні",
  Off: "вимкнено",
  Inactive: "неактивний",
  False: "ні",
  "Not pressed": "не натиснуто",
  Park: "P",
  "Not active": "неактивний",
  Open: "відкрито",
  Closed: "закрито",
  Low: "низький",
  Yes: "так",
  On: "увімкнено",
  Active: "активний",
  True: "так",
};

export function stateWord(state: string, texts: Record<string, string> | undefined): string {
  const lang = language();
  if (lang === "uk") return STATE_UK[state] ?? texts?.ukr ?? state;
  if (lang === "ru") return texts?.rus ?? state;
  return state;
}

/** A state that is set, among dozens of the same thing that are not. */
export const isSet = (value: Reading | null | undefined): boolean => /^(?:on|yes|true|active|pressed|detected|fault|error)$/i.test(value?.state ?? "");

/** A reading's decimals are its converter's own: the smallest and largest are written with them too. */
export const decimalsOf = (text: string | null | undefined): number => /\.(\d+)$/.exec(text ?? "")?.[1].length ?? 0;

/** A reading as the data tells it, live or kept with a fault code. */
export type Reading = Pick<LiveReadValue, "value" | "unit" | "state" | "stateTexts">;

/** The reading as a number a line can be drawn of: not a state, not a text. */
export function numberOf(value: Reading | null | undefined): number | null {
  if (value === null || value === undefined || value.state !== null || value.value === null) return null;
  const number = Number(value.value);
  return Number.isFinite(number) ? number : null;
}

export const numberText = (number: number, value: Reading): string => fixed(number, decimalsOf(value.value));

/** The reading as the page writes it, with its unit. */
export function valueText(value: Reading | null | undefined): string {
  if (value === null || value === undefined) return "—";
  if (value.state !== null) return stateWord(value.state, value.stateTexts);
  const number = numberOf(value);
  if (number === null) return value.value ?? "—";
  const unit = unitWord(value.unit);
  return unit === "" ? numberText(number, value) : `${numberText(number, value)} ${unit}`;
}

/** Why a row has no reading: the block refused the identifier, or nothing came back three times. */
export function missingText(entry: LiveReadEntryStatus | undefined): string | null {
  if (entry === undefined || !entry.dropped) return null;
  return entry.negativeResponse === "RequestOutOfRange" ? T("немає в блоці") : T("не відповідає");
}
