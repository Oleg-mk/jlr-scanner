import { unitWord } from "./liveView";
import type { PageId } from "./pages";
import { counts, fixed, whole } from "./words";

/** What the pages of the checks made with the car in hand say beside what they show (ADR-0055, ADR-0056, ADR-0057). */

/** A mark is told by its shape: a tick, a cross, three dots for what has still to learn, an arrow for what comes next, a dash. */
export type MarkId = "GOOD" | "BAD" | "LEARNING" | "NEXT" | "WAITING" | "SILENT";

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
  /** The report is asked for by one of the steps: its key stands with them. */
  hasReport?: boolean;
  page: PageId | null;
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
