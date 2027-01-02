import type { CheckReading } from "./contracts.generated";
import { unitWord } from "./liveView";
import type { Gone } from "./mileageTable";
import type { Goal, PageId } from "./pages";
import { unitText } from "./sayings";
import { counts, fixed, T, whole } from "./words";

/** What the pages of the checks made with the car in hand say beside what they show (ADR-0055 to ADR-0059). */

/**
 * A mark is told by its shape: a tick, a cross, an exclamation for what is only to be watched, three dots for what has still
 * to learn, an arrow for what comes next, a dash.
 */
export type MarkId = "GOOD" | "WARN" | "BAD" | "LEARNING" | "NEXT" | "WAITING" | "SILENT";

/** One of the four numbers of this moment over a page. */
export interface Tile {
  title: string;
  words: string;
  figure: string;
  /** The figure is a word, and stands smaller. */
  isWord?: boolean;
  /** Whether it is as the check asks for: a tick or a cross before its words. */
  mark?: MarkId | null;
  /** The check waits for this one: a rim round it. */
  isNow?: boolean;
}

/** What stands under a page's numbers, with its mark. */
export interface Fact {
  mark: MarkId;
  words: string;
  note: string | null;
}

/** What is to be done at this very moment, while the car is driven: read at a glance. */
export interface Moment {
  mark: MarkId;
  title: string;
  text: string;
}

/** One thing in the way, or one thing to do next. */
export interface Todo {
  title: string | null;
  text: string | null;
  steps: string[];
  /** What may be wrong, a line for each. */
  causes?: readonly string[];
  /** Where the rest of them stand, when these are not all. */
  rest?: { words: string; page: PageId };
  /** The report is asked for by one of the steps: its key stands with them, in one word where another key stands beside it. */
  hasReport?: boolean | "BRIEF";
  /** What the page begins from here beside its check, and whether it is the one step it is for now; what is here already wants no car. */
  start?: { words: string; isMain: boolean; isHere?: boolean };
  /** Where it leads. */
  page: Goal | null;
  also?: Goal;
}

/** What the person does now, or what the check has found. */
export interface Order {
  head: string;
  /** The order itself, large: read at a glance by the one who holds the laptop. */
  big: string | null;
  text: string | null;
  now: Moment | null;
  facts: ReadonlyArray<readonly [name: string, value: string]>;
  todo: Todo[];
  foot: string | null;
}

export const NOTHING: Order = { head: "", big: null, text: null, now: null, facts: [], todo: [], foot: null };

/** A dash for what is not known. */
export const NONE = "—";
/** A figure and its unit go to the next line together. */
export const unbroken = (text: string): string => text.trim().replaceAll(" ", "\u00a0");
/** A unit of two words is not torn at its slash: 31 км/год. For words that run on to a next line. */
export const wholeUnits = (text: string): string => text.replace(/(\p{L})\/(?=\p{L})/gu, "$1/\u2060");
/** 706 rpm; a dash where the car has not said it. */
export const figureOf = (value: number | null, unit: string): string => (value === null ? NONE : unbroken(`${fixed(value, 0)} ${unitWord(unit)}`));
/** "214 times". */
export const howOften = (count: number): string => unbroken(`${whole(count)} ${counts(count, "раз", "рази", "разів")}`);
/** "14 seconds": for how long. */
export const secondsWord = (seconds: number): string => unbroken(`${whole(seconds)} ${counts(seconds, "секунду", "секунди", "секунд")}`);

/** One thing at a time: a cross stands on the number the box beside speaks of, and on no other; nothing where it is not judged now. */
export const markOf = (fits: boolean | null, isSpokenOf: boolean): MarkId | null => (fits === null ? null : fits ? "GOOD" : isSpokenOf ? "BAD" : null);

/** A number of this moment against what it is to be within: `words` stand under its name while nothing is asked of it, `right` where it is so. */
export function numberTile(title: string, reading: CheckReading | null, unit: string, mark: MarkId | null, says: { words: string; right: string; unknown: string }): Tile {
  const { value, min, max } = reading ?? { value: null, min: null, max: null };
  const figure = figureOf(value, unit);
  if (value === null) return { title, words: says.unknown, figure, mark: null };
  if (mark === null || min === null || max === null) return { title, words: says.words, figure, mark: null };
  if (mark === "GOOD") return { title, words: says.right, figure, mark };
  return { title, words: value < min ? T("від {n}", { n: fixed(min, 0) }) : T("до {n}", { n: fixed(max, 0) }), figure, mark };
}

/** How far the car has gone, where a page's own numbers are set against it. */
export const mileageTile = (gone: Gone | null): Tile =>
  gone === null
    ? { title: T("Пробіг"), figure: NONE, words: T("авто не назвало") }
    : { title: T("Пробіг"), figure: unbroken(`${whole(gone.value)} ${unitText(gone.unit)}`), words: gone.isPanel ? T("за панеллю приладів") : T("за блоками авто") };
