import type { Car } from "../cars";

/**
 * The show of the program in a browser (ADR-0066): this very window, over the answers its digital model gave beforehand. One
 * model was written down, with a few things that may be wrong with it, and the window offers no other; where a part stands for
 * the whole, it says how much the program has. In the program itself there is no show, and nothing here is on.
 */
export interface Show {
  /** The model that was written down, and its engine. */
  car: Car["key"];
  engine: string;
  /** So many sets of faults of it, and these of its other troubles. */
  faults: number;
  troubles: readonly number[];
  /** How many models the program has; and for this one, of what the show has a part. */
  whole: Readonly<Record<"models" | "complaints" | "parameters", number>>;
}

let on: Show | null = null;
export const show = (): Show | null => on;
export function beShow(next: Show | null): void {
  on = next;
}

/** Whether a car can be put together here. */
export const isShown = ({ key }: Pick<Car, "key">): boolean => on === null || on.car === key;
