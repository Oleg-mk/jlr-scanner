import type { ReactElement } from "react";
import { thingName, type Often, type Thing } from "./alarmView";
import { BONNET, CABIN, LAID, laid, MIRRORED, mirrored, PLACES, sideOf, TAILGATE, type Point } from "./carPlaces";
import { CarShape } from "./CarShape";
import type { CarSide } from "./contracts.generated";

/**
 * Where on the car the alarm was set off (ADR-0065): each place by its own mark, and over the car or under it how many times.
 * All that it shows is said in words beside it.
 */

/** What shows the place, on the left side, and for a driver who sits there. What shows by the wheels has no mark of its own. */
const FRONT_DOOR = <path className="alleaf" d="M75 178L51 237" />;
const REAR_DOOR = <path className="alleaf" d="M73 266L50 322" />;
const lid = (d: string) => (
  <>
    <path className="alfill" d={d} />
    <path className="aledge" d={d} />
  </>
);
const MARKS: Partial<Record<Thing, ReactElement>> = {
  DRIVER: FRONT_DOOR,
  PASSENGER: FRONT_DOOR,
  REAR_LEFT: REAR_DOOR,
  REAR_RIGHT: REAR_DOOR,
  BONNET: lid(BONNET),
  TAILGATE: lid(TAILGATE),
  ROOF: lid(CABIN),
  CABIN: (
    <>
      <path className="alfill" d={CABIN} />
      <g className="alwave">
        <path d="M133 229.2A32 32 0 0 0 187 229.2" />
        <path d="M114 250.5A60 60 0 0 0 206 250.5" />
        <path d="M110 286.8A90 90 0 0 0 210 286.8" />
        <path d="M110 321.1A120 120 0 0 0 210 321.1" />
      </g>
      <circle className="aldot" cx="160" cy="212" r="7" />
    </>
  ),
  START: <circle className="aldot" cx="146" cy="214" r="6" />,
};

interface Mark {
  thing: Thing;
  count: number;
  isMirrored: boolean;
  /** Where its number hangs from, and where that stands. */
  from: Point;
  x: number;
  isOver: boolean;
  words: string;
  /** On which side of the number its words have room; on neither where the numbers stand close, and then the list has them. */
  side: "after" | "before" | null;
}

const [OVER, UNDER] = [26, 294];
const [LEFT, RIGHT] = [-16, 492];
/** A number is round; its words stand so far from its middle. */
const ROUND = 13;
const BESIDE = 20;
/** How wide a letter is where the words are the largest. */
const LETTER = 11.5;

/** Every place with its number: in two rows, none of them over another. */
function marksOf(things: readonly Often[], driver: CarSide | null): Mark[] {
  const marks = things.flatMap<Mark>(({ thing, times }) => {
    const place = PLACES[thing];
    const side = place === undefined ? null : sideOf(place, driver);
    if (place === undefined || side === null) return [];
    const isMirrored = side === "RIGHT";
    const from = laid(isMirrored ? mirrored(place.at) : place.at);
    return [{ thing, count: times.length, isMirrored, from, x: from[0], isOver: from[1] < 160, words: thingName(thing), side: null }];
  });
  for (const row of [true, false]) {
    const its = marks.filter(({ isOver }) => isOver === row).sort((a, b) => a.x - b.x);
    its.forEach((one, at) => {
      if (at > 0) one.x = Math.max(one.x, its[at - 1].x + 2 * ROUND + 4);
    });
    const taken = its.map(({ x }) => [x - ROUND - 2, x + ROUND + 2]);
    // The most frequent has the first choice of room.
    for (const one of marks.filter((each) => its.includes(each))) {
      const width = one.words.length * LETTER;
      const room = { after: [one.x + BESIDE, one.x + BESIDE + width], before: [one.x - BESIDE - width, one.x - BESIDE] };
      const isFree = ([from, to]: number[]) => from >= LEFT && to <= RIGHT && taken.every(([a, b]) => to <= a || from >= b);
      one.side = isFree(room.after) ? "after" : isFree(room.before) ? "before" : null;
      if (one.side !== null) taken.push(room[one.side]);
    }
  }
  return marks;
}

export interface AlarmCarProps {
  /** The most frequent first. */
  things: readonly Often[];
  driver: CarSide | null;
  isTwoSeater: boolean;
}

export function AlarmCar({ things, driver, isTwoSeater }: AlarmCarProps) {
  const marks = marksOf(things, driver);
  return (
    <svg className="crcar" viewBox="-16 6 508 308" aria-hidden="true">
      <g transform={LAID}>
        <CarShape driver={driver} isTwoSeater={isTwoSeater} isRocked={marks.some(({ thing }) => thing === "TILT")} />
        {marks.map(({ thing, isMirrored }) => (
          <g transform={isMirrored ? MIRRORED : undefined} key={thing}>
            {MARKS[thing]}
          </g>
        ))}
      </g>
      {marks.map(({ thing, count, from: [x0, y0], x, isOver, words, side }) => {
        const y = isOver ? OVER : UNDER;
        return (
          <g className="no" key={thing}>
            <path className="althread" d={`M${x0} ${y0}L${x} ${isOver ? y + ROUND : y - ROUND}`} />
            <circle cx={x} cy={y} r={ROUND} />
            <text x={x} y={y + 7} textAnchor="middle">
              {count}
            </text>
            {side === null ? null : (
              <text className="alsay" x={side === "after" ? x + BESIDE : x - BESIDE} y={y + 6} textAnchor={side === "after" ? undefined : "end"}>
                {words}
              </text>
            )}
          </g>
        );
      })}
    </svg>
  );
}
