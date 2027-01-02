import type { CauseAdvice, CauseKind, CauseTurn, CheckPage, HeldFaultCode } from "./contracts.generated";
import everyday from "./everyday.json";
import { lastTime } from "./faultTimes";
import { wording } from "./proceduresView";
import type { Place } from "./pages";
import { listed } from "./sayings";
import type { Causes, Complaints } from "./session";
import { ANSWERED, isExplained, nameOfBlock, type Fault, type View } from "./view";
import { raised, T, W, type Language } from "./words";

/**
 * «Пошук причини» (ADR-0053, the owner's «Так, роби» of 2026-12-26): what the driver complains of, set against the
 * codes of the car, and what SDD would look at first because of it. The core answers by SDD's own rules; here its
 * answer is put in words. Nothing of it is asked of the car.
 */

/** The codes of the car as the rules ask of them; an answer speaks of them by their places here. */
export const heldOf = (view: View): HeldFaultCode[] => view.faults.map(({ block, code, status }) => ({ ecuFamily: block, code, status }));

// ---------------------------------------------------------------- the complaints

export interface Complaint {
  id: string;
  name: string;
  /** The codes of the car that concern it. */
  codes: string[];
  /** One of them speaks of this very complaint, and not only of the system it belongs to. */
  byCode: boolean;
  /** Its name as the search goes through it. */
  text: string;
}

/** The complaints of one system of the car. */
export interface System {
  name: string;
  text: string;
  rows: Complaint[];
}

export const complaintsOf = ({ codes, choice }: Complaints, tongue: Language): System[] =>
  choice.groups.map((group) => {
    const system = wording(group.title, tongue);
    const rows = group.complaints.map((one) => {
      const name = wording(one.phrase, tongue);
      const its = [...new Set(one.codes.map((place) => codes[place].code))];
      return { id: one.id, name, codes: its, byCode: one.byCode, text: plain(name) };
    });
    return { name: system, text: plain(system), rows };
  });

/** The rows that pass, under the systems they stand in. */
export const only = (systems: readonly System[], passes: (row: Complaint) => boolean): System[] =>
  systems.map((one) => ({ ...one, rows: one.rows.filter(passes) })).filter(({ rows }) => rows.length > 0);

/** What a driver says, by how his words begin, and how the list says the same; with a space at its end a word is whole. */
const EVERYDAY = everyday as unknown as Record<Language, ReadonlyArray<readonly [said: string[], listed: string[]]>>;

/** Words that tell nothing about a trouble: nobody is held to them. */
const SMALL: Record<Language, ReadonlySet<string>> = {
  uk: new Set("і й та в у на з із зі до при під від час коли дуже авто машина є мене мій бік повний ніч ночі вночі всю".split(" ")),
  en: new Set("the a an is are in on of off from when car my does goes going keeps it very and at for all night".split(" ")),
  ru: new Set("и в на с со при под от когда очень авто машина есть у меня мой бок полный ночь ночи ночью всю".split(" ")),
};
/** The word that turns the rest round counts only where all that was typed is found together. */
const NOT: Record<Language, string> = { uk: "не", en: "not", ru: "не" };

/** Without capitals and apostrophes, with a space on both sides of every word. */
export const plain = (text: string): string =>
  ` ${text
    .toLowerCase()
    .replace(/[’'`ʼ]/g, "")
    .replace(/ё/g, "е")
    .replace(/[^\p{L}\p{N}]+/gu, " ")
    .trim()} `;

/** A word without its ending: «двері» and «дверей» are one; a short one that ends in a consonant has none to lose. */
function stem(word: string): string {
  const { length } = word;
  if (length > 5) return word.slice(0, length > 7 && length < 11 ? -3 : -2);
  return length > 3 && /[аеєиіїоуюяьйыaeiouys]$/.test(word) ? word.slice(0, -1) : word;
}

/**
 * The complaints that have all of what was typed, in the list's words or in a driver's; where none has, those that
 * have the most of it.
 */
export function matching(systems: readonly System[], typed: string, tongue: Language): System[] {
  const words = plain(typed).split(" ").filter((word) => word !== "" && !SMALL[tongue].has(word));
  if (words.length === 0) return [...systems];
  const telling = words.map((word) => word !== NOT[tongue]);
  // A typed word may name the system itself; what the list calls it otherwise stands for the system only where it begins with it.
  const forms = words.map((word, at) => ({
    own: ` ${telling[at] ? stem(word) : `${word} `}`,
    listed: EVERYDAY[tongue].filter(([said]) => said.some((one) => `${word} `.startsWith(one))).flatMap(([, of]) => of.map((one) => ` ${one}`)),
  }));
  const found = new Map(
    systems.flatMap(({ text: system, rows }) =>
      rows.map(({ id, text }) => [
        id,
        forms.map(
          ({ own, listed }) =>
            text.includes(own) || system.includes(own) || listed.some((one) => text.includes(one) || system.startsWith(one)),
        ),
      ]),
    ),
  );
  const those = (pass: (its: boolean[]) => boolean) => only(systems, ({ id }) => pass(found.get(id) ?? []));
  const all = those((its) => its.every(Boolean));
  if (all.length > 0) return all;
  const count = (its: boolean[]) => its.filter((one, at) => one && telling[at]).length;
  const most = Math.max(...[...found.values()].map(count));
  if (most > 1) return those((its) => count(its) === most);
  // One word in common and no more: the rarest of them says the most.
  const often = words.map((_, at) => (telling[at] ? [...found.values()].filter((its) => its[at]).length : 0));
  const rarest = often.indexOf(Math.min(...often.filter((times) => times > 0)));
  return those((its) => its[rarest]);
}

// ---------------------------------------------------------------- what to look at

const KIND: Record<CauseKind, string> = {
  CHECK: W("Перевірка"),
  BULLETIN: W("Бюлетень"),
  GUIDE: W("Довідка"),
  SERVICE: W("Сервіс"),
  SELF_TEST: W("Самотест"),
  CODE: W("Код"),
};
const TURNS: ReadonlyArray<readonly [CauseTurn, string]> = [
  ["FIRST", W("Перевірити спершу")],
  ["NEXT", W("Перевірити потім")],
  ["GENERAL", W("Загальні перевірки")],
];

/** The pages that make a check of SDD's own, and the view of what the alarm remembers, to which SDD itself sends nobody (ADR-0065). */
const PAGE_OF: Record<CheckPage, Place> = { STOP_START: "stopstart", MISFIRE: "misfire", GEARBOX: "gearbox", FUEL_TRIM: "fueltrim", AD_BLUE: "adblue", ALARM_MEMORY: "alarm" };

/** Where a row leads: to the code among the faults, to the check itself, to the procedure step by step, to the block's own test. */
export type Lead = { to: "fault"; fault: Fault } | { to: "page"; page: Place } | { to: "procedure"; id: string } | { to: "test"; key: string };

export interface Row {
  no: number;
  kind: string;
  name: string;
  /** Why it is here, and the number to look it up by. */
  why: string;
  /** For a code, what may be wrong where the block keeps it (ADR-0054). */
  causes: string[];
  lead: Lead | null;
}

export interface Answer {
  parts: Array<{ turn: string; rows: Row[] }>;
  /** Of how many codes of the car so many concern what is complained of. */
  codes: number;
  concerned: number;
  /** Some of the rows are documents of the maker's. */
  documents: boolean;
  /** What there is besides, and DX does not do, in one line. */
  notDone: string;
  /** The codes that have to do with something else, by their blocks. */
  others: string[];
  waiting: number;
  byConfiguration: boolean;
}

/** A name inside a line begins small, unless it is letters: «двигун», «ABS». */
const lowered = (name: string): string => (/^[А-ЯҐЄІЇЁ][а-яґєіїё’]/.test(name) ? name.charAt(0).toLowerCase() + name.slice(1) : name);

export function answerOf({ codes, list }: Causes, view: View, tongue: Language): Answer {
  const faultAt = (place: number) => view.faults.find((one) => one.block === codes[place].ecuFamily && one.code === codes[place].code);
  /** Which block a code is of, and how long ago it was there. */
  const placeOf = (place: number): string[] => {
    const fault = faultAt(place);
    const last = fault === undefined ? null : lastTime(fault);
    return [lowered(nameOfBlock(view, codes[place].ecuFamily)), ...(last === null ? [] : [last.main])];
  };
  const why = ({ kind, codes: places }: CauseAdvice): string[] => {
    const names = [...new Set(places.map((place) => codes[place].code))];
    if (names.length === 0) return [T("через саму скаргу")];
    if (kind === "CODE") return [names[0], ...placeOf(places[0])];
    if (names.length > 1) return [T("через коди {list}", { list: listed(names) })];
    return [T("через код {code}", { code: names[0] }), ...(kind === "CHECK" ? placeOf(places[0]) : [])];
  };
  const rowOf = (one: CauseAdvice, no: number): Row => {
    const { kind, title, number, procedure, selfTest, page } = one;
    // It is not SDD's, and has its name and its reason from us.
    const isAlarm = page === "ALARM_MEMORY";
    const said = isAlarm ? [T("блок кузова пам’ятає останні рази")] : [...(number === null ? [] : [number]), ...why(one)];
    let name = isAlarm ? T("Що вмикало сигналізацію") : title === null ? "" : wording(title, tongue);
    let lead: Lead | null = null;
    const itself = kind === "CODE" ? faultAt(one.codes[0]) : undefined;
    if (kind === "CODE") name = itself?.text ?? T("Опису цього коду поки немає");
    if (page !== null) lead = { to: "page", page: PAGE_OF[page] };
    else if (kind === "CODE" || kind === "CHECK") {
      // The code is opened where there is more to read of it than its line.
      const fault = one.codes.map(faultAt).find((fault) => fault !== undefined && isExplained(fault));
      if (fault !== undefined) lead = { to: "fault", fault };
    } else if (procedure !== null) {
      lead = { to: "procedure", id: procedure };
      if (one.protected) said.push(T("потрібен захищений доступ"));
    } else if (selfTest !== null) {
      name = nameOfBlock(view, selfTest.ecuFamily);
      const block = view.blocks.find(({ id }) => id === selfTest.ecuFamily);
      if (block !== undefined && ANSWERED.has(block.state)) lead = { to: "test", key: `${selfTest.ecuFamily}|test|${selfTest.testId}` };
      else said.push(T("блок не відповідає"));
    }
    return { no, kind: T(KIND[kind]), name, why: said.join(" · "), causes: itself?.causes ?? [], lead };
  };
  let no = 0;
  const parts = TURNS.map(([turn, words]) => ({
    turn: T(words),
    rows: list.advice.filter((one) => one.turn === turn).map((one) => rowOf(one, ++no)),
  })).filter(({ rows }) => rows.length > 0);
  const rest = codes.map((code, place) => ({ ...code, place })).filter(({ place }) => !list.codes.includes(place));
  const others = [...new Set(rest.map((one) => one.ecuFamily))].map((block) => {
    const its = rest.filter((one) => one.ecuFamily === block);
    const words = its.length === 1 ? faultAt(its[0].place)?.text : undefined;
    return `${block} ${its.map((one) => one.code).join(", ")} — ${words ?? nameOfBlock(view, block)}`;
  });
  const notDone = list.notDone.map(({ kind, title }) => {
    const name = lowered(wording(title, tongue));
    return kind === "SELF_TEST" ? T("самотест: {name}", { name }) : name;
  });
  return {
    parts,
    codes: codes.length,
    concerned: list.codes.length,
    documents: list.advice.some(({ kind }) => kind === "BULLETIN" || kind === "GUIDE"),
    notDone: notDone.length === 0 ? "" : `${raised(notDone.join(", "))}.`,
    others,
    waiting: list.waitingForEngine,
    byConfiguration: list.byConfiguration,
  };
}
