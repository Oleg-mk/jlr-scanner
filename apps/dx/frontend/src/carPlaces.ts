import type { Often, Thing } from "./alarmView";
import type { CarSide } from "./contracts.generated";

/**
 * Where things stand on the car from above, which «Аварії» and «Сигналізація» draw on (ADR-0060, ADR-0065). It is drawn
 * standing, its front up and its left side on the left, for a driver who sits there.
 */

export type Point = readonly [x: number, y: number];
/** It is laid down by one turn: its front is on the right, and its left side is up. */
export const LAID = "translate(480 0) rotate(90)";
export const laid = ([x, y]: Point): Point => [480 - y, x];
/** The same on its other side. */
export const MIRRORED = "translate(320 0) scale(-1 1)";
export const mirrored = ([x, y]: Point): Point => [320 - x, y];

export const BONNET = "M106 150C108 116 112 90 120 66C140 61 180 61 200 66C208 90 212 116 214 150C186 142 134 142 106 150Z";
export const CABIN = "M103 199C124 189 196 189 217 199L220 356C200 366 120 366 100 356Z";
export const TAILGATE = "M91 391C116 404 204 404 229 391L236 414C222 430 98 430 84 414Z";

/** A place at which the alarm is set off. */
interface Place {
  /** Whose it is: the car's own, the one on the left or on the right of it, or the driver's and the passenger's. */
  of: "car" | "left" | "right" | "driver" | "passenger";
  /** Where its number hangs from, on the left side, and for a driver who sits there. */
  at: Point;
}
const FRONT_DOOR: Point = [48, 237];
const REAR_DOOR: Point = [47, 322];
/** A button of the key, another module and a cause nobody knows have none. */
export const PLACES: Partial<Record<Thing, Place>> = {
  DRIVER: { of: "driver", at: FRONT_DOOR },
  PASSENGER: { of: "passenger", at: FRONT_DOOR },
  REAR_LEFT: { of: "left", at: REAR_DOOR },
  REAR_RIGHT: { of: "right", at: REAR_DOOR },
  BONNET: { of: "car", at: [214, 108] },
  TAILGATE: { of: "car", at: [226, 410] },
  ROOF: { of: "car", at: [217, 265] },
  CABIN: { of: "car", at: [217, 304] },
  TILT: { of: "car", at: [63, 352] },
  START: { of: "driver", at: [140, 214] },
};

/** On which side it is; null where that hangs on the driver's, and his is not known. */
export function sideOf({ of }: Place, driver: CarSide | null): CarSide | null {
  if (of === "car" || of === "left") return "LEFT";
  if (of === "right") return "RIGHT";
  return driver === null || of === "driver" ? driver : driver === "LEFT" ? "RIGHT" : "LEFT";
}
/** Whether any of them has a place on the car at all. */
export const isPlaced = (things: readonly Often[]): boolean => things.some(({ thing }) => PLACES[thing] !== undefined);
/** Some of them stand where nobody knows the side of. */
export const isSideAwaited = (things: readonly Often[], driver: CarSide | null): boolean =>
  things.some(({ thing }) => {
    const place = PLACES[thing];
    return thing === "REAR_DRIVER" || thing === "REAR_PASSENGER" || (place !== undefined && sideOf(place, driver) === null);
  });
