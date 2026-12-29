import { unitWord } from "./liveView";
import type { PageId } from "./pages";
import { counts, fixed, whole } from "./words";

/** What the pages of the checks made with the car in hand say beside what they show (ADR-0055 to ADR-0058). */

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
  /** The report is asked for by one of the steps: its key stands with them. */
  hasReport?: boolean;
  /** The pages it leads to. */
  page: PageId | null;
  also?: PageId;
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
/** 706 rpm; a dash where the car has not said it. */
export const figureOf = (value: number | null, unit: string): string => (value === null ? NONE : unbroken(`${fixed(value, 0)} ${unitWord(unit)}`));
/** "214 times". */
export const howOften = (count: number): string => unbroken(`${whole(count)} ${counts(count, "раз", "рази", "разів")}`);
