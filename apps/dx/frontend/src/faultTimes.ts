import type { FaultCounters, FaultMoment, FaultRecords } from "./contracts.generated";
import { parameterName, valueText, type NameTables } from "./liveView";
import type { Fault } from "./view";
import { clock, counts, day, dayShort, T, unit, whole } from "./words";

/**
 * When each code was set (ADR-0052): what its block wrote down the first time and the last, and what it has counted
 * since. The kilometres are the car's own, the date is by the block's clock where its pace was measured, and what a
 * block did not write down is not shown.
 */


const kmOf = (moment: FaultMoment): string | null =>
  moment.kilometres === null ? null : `${whole(moment.kilometres)} ${unit("km")}`;

/** How far the car has gone since. */
function agoOf(moment: FaultMoment): string | null {
  if (moment.kilometresAgo === null) return null;
  return moment.kilometresAgo < 1 ? T("на цьому ж пробігу") : T("{n} км тому", { n: whole(moment.kilometresAgo) });
}

const dateOf = (moment: FaultMoment): Date | null => (moment.atUnixMs === null ? null : new Date(moment.atUnixMs));

/** Whether a moment says when it was, by the car's distance or by the day. */
const says = (moment: FaultMoment | null): moment is FaultMoment =>
  moment !== null && (moment.kilometres !== null || moment.atUnixMs !== null);

/** Whether a moment holds anything to show. */
const holds = (moment: FaultMoment | null): moment is FaultMoment => moment !== null && (moment.readings.length > 0 || says(moment));

export const isTold = (kept: FaultRecords | null): kept is FaultRecords =>
  kept !== null && (holds(kept.first) || holds(kept.last) || countersOf(kept.counters).length > 0);

/** A moment in short: what matters most of it, and the rest in small. */
export interface InShort {
  main: string;
  small: string | null;
}

/** The first time in short: where it was, and then how far back and when. */
export function firstTime(fault: Fault): InShort | null {
  const first = fault.kept?.first ?? null;
  return says(first) ? inShort(first, [kmOf(first), agoOf(first)]) : null;
}

/** The last time in short: how far back it is, and then where and when. */
export function lastTime(fault: Fault): InShort | null {
  const last = fault.kept?.last ?? null;
  return says(last) ? inShort(last, [agoOf(last), kmOf(last)]) : null;
}

function inShort(moment: FaultMoment, places: Array<string | null>): InShort {
  const date = dateOf(moment);
  const told = [...places, date === null ? null : dayShort(date)].filter((text) => text !== null);
  return { main: told[0], small: told.length > 1 ? told.slice(1).join(" · ") : null };
}

/** One of the two moments in a line: «149 000 км, 02.12.2026». */
function placeOf(moment: FaultMoment | null): string | null {
  if (!says(moment)) return null;
  const date = dateOf(moment);
  return [kmOf(moment), date === null ? null : dayShort(date)].filter((text) => text !== null).join(", ");
}

/** Both times in words, for the report: one line where they are one. */
export function timesOf(fault: Fault): string[] {
  const first = placeOf(fault.kept?.first ?? null);
  const last = placeOf(fault.kept?.last ?? null);
  if (first !== null && first === last) return [first];
  return [
    first === null ? null : T("вперше: {place}", { place: first }),
    last === null ? null : T("востаннє: {place}", { place: last }),
  ].filter((text) => text !== null);
}

export interface MomentRow {
  label: string;
  values: Array<{ main: string; small: string | null }>;
}

/** One moment twice: a code that came again within a kilometre has two, and their readings tell them apart. */
const same = (a: FaultMoment, b: FaultMoment): boolean => JSON.stringify(a) === JSON.stringify(b);

/** The two moments side by side: where the car was, when, and every reading the block wrote down then. */
export function momentsOf(kept: FaultRecords, names: NameTables): { columns: string[]; rows: MomentRow[] } {
  const { first, last } = kept;
  const both: Array<[string, FaultMoment | null]> =
    first !== null && last !== null && same(first, last)
      ? [[T("Вперше і востаннє"), last]]
      : [
          [T("Вперше"), first],
          [T("Востаннє"), last],
        ];
  const columns = both.filter((one): one is [string, FaultMoment] => holds(one[1]));
  const moments = columns.map(([, moment]) => moment);
  const rows: MomentRow[] = [];
  const add = (label: string, valueOf: (moment: FaultMoment) => [string | null, string | null]) => {
    const values = moments.map((moment) => {
      const [main, small] = valueOf(moment);
      return { main: main ?? "—", small };
    });
    if (values.some((value) => value.main !== "—")) rows.push({ label, values });
  };
  add(T("Пробіг"), (moment) => [kmOf(moment), agoOf(moment)]);
  add(T("Дата"), (moment) => {
    const date = dateOf(moment);
    return date === null ? [null, null] : [day(date), clock(date)];
  });
  const readings = [...new Set(moments.flatMap((moment) => moment.readings.map((reading) => reading.name)))];
  for (const name of readings) {
    const texts = moments.flatMap((moment) => moment.readings).find((reading) => reading.name === name)?.nameTexts ?? {};
    add(parameterName(name, texts, names), (moment) => {
      const reading = moment.readings.find((one) => one.name === name);
      return [reading === undefined ? null : valueText(reading), null];
    });
  }
  return { columns: columns.map(([label]) => label), rows };
}

/** What the block has counted, in its working cycles. */
export function countersOf(counters: FaultCounters | null): Array<[label: string, value: string]> {
  if (counters === null) return [];
  const { occurrences, cyclesSinceLast, passedSinceLast, cyclesSinceFirst, testNow } = counters;
  const out: Array<[string, string]> = [];
  if (occurrences !== null) out.push([T("Виникав"), `${occurrences} ${counts(occurrences, "раз", "рази", "разів")}`]);
  if (cyclesSinceLast !== null) out.push([T("Робочих циклів від останнього разу"), String(cyclesSinceLast)]);
  if (passedSinceLast !== null) out.push([T("З них без збою"), String(passedSinceLast)]);
  if (cyclesSinceFirst !== null) out.push([T("Робочих циклів від першого разу"), String(cyclesSinceFirst)]);
  if (testNow !== null) {
    out.push([
      T("Перевірка блока зараз"),
      testNow === 0 ? T("ще не виконувалась") : testNow > 0 ? T("бачить несправність") : T("несправності не бачить"),
    ]);
  }
  return out;
}

/** A count that has come to its end stays there, and says only "so many or more". */
const FULL = 255;

/**
 * Whether these cannot all be right, by the three things SDD warns of: more good cycles than there were, a first time later
 * than the last, or more times than there are cycles between the two.
 */
export function areAtOdds(counters: FaultCounters | null): boolean {
  if (counters === null) return false;
  const { occurrences, cyclesSinceLast: last, passedSinceLast: passed, cyclesSinceFirst: first } = counters;
  if (last === null) return false;
  if (passed !== null && passed > last) return true;
  if (first === null || first >= FULL) return false;
  return first < last || (occurrences !== null && occurrences > first - last + 1);
}

/** Codes that came together: SDD's events, on the car's own line of kilometres. */
export interface Event {
  key: string;
  /** The first time of the codes in it; none for the codes that say nothing of the kilometres. */
  first: InShort | null;
  faults: Fault[];
}

/** The codes by the kilometres they came at, the newest first; those without them stand last. */
export function eventsOf(faults: readonly Fault[]): Event[] {
  const held = new Map<number, Fault[]>();
  const rest: Fault[] = [];
  for (const fault of faults) {
    const event = fault.kept?.event ?? null;
    if (event === null) rest.push(fault);
    else held.set(event, [...(held.get(event) ?? []), fault]);
  }
  const events = [...held].sort(([a], [b]) => b - a).map(([event, its]): Event => ({ key: `e${event}`, first: firstTime(its[0]), faults: its }));
  return rest.length > 0 ? [...events, { key: "rest", first: null, faults: rest }] : events;
}
