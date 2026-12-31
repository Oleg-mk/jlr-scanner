import type { ReactElement } from "react";
import type { Crash, CrashFrom, CrashPart, CrashSeat, CrashSide } from "./contracts.generated";

/**
 * The car from above (ADR-0060, the owner's «Так, будуємо» of 2026-12-30): where it was hit, what went off, in which order,
 * and who was fastened. It is any car, and what is not of this one's record is only outlined. All that it shows is said in
 * words beside it.
 */

type Point = readonly [x: number, y: number];
/** It is drawn standing, its front up and its left side on the left, and laid down by one turn: its front is on the right. */
const LAID = "translate(480 0) rotate(90)";
const laid = ([x, y]: Point): Point => [480 - y, x];
/** The same on its other side. */
const MIRRORED = "translate(320 0) scale(-1 1)";
const mirrored = ([x, y]: Point): Point => [320 - x, y];

const Both = ({ d }: { d: string }) => (
  <>
    <path d={d} />
    <path transform={MIRRORED} d={d} />
  </>
);

/** What is drawn for each part, and where its number stands. Those of the two front seats are drawn for a driver on the left. */
const PARTS: Record<CrashPart, { of: "front" | "car"; shape: ReactElement; number: Point }> = {
  DRIVER_AIRBAG: { of: "front", shape: <ellipse cx="126" cy="236" rx="22" ry="13" />, number: [126, 237] },
  PASSENGER_AIRBAG: { of: "front", shape: <ellipse cx="194" cy="233" rx="25" ry="16" />, number: [194, 233] },
  DRIVER_KNEE_AIRBAG: { of: "front", shape: <rect x="106" y="205" width="40" height="8" rx="4" />, number: [126, 201] },
  DRIVER_BELT: { of: "front", shape: <path d="M106 294L146 258" />, number: [126, 276] },
  PASSENGER_BELT: { of: "front", shape: <path d="M214 294L174 258" />, number: [194, 276] },
  STEERING_COLUMN: { of: "front", shape: <ellipse cx="126" cy="221" rx="17" ry="5.5" />, number: [157, 210] },
  LEFT_SIDE_AIRBAG: { of: "car", shape: <rect x="91" y="246" width="9" height="48" rx="4.5" />, number: [94, 270] },
  RIGHT_SIDE_AIRBAG: { of: "car", shape: <rect x="220" y="246" width="9" height="48" rx="4.5" />, number: [226, 270] },
  LEFT_CURTAIN: { of: "car", shape: <rect x="81" y="190" width="6" height="164" rx="3" />, number: [84, 330] },
  RIGHT_CURTAIN: { of: "car", shape: <rect x="233" y="190" width="6" height="164" rx="3" />, number: [236, 330] },
  REAR_LEFT_BELT: { of: "car", shape: <path d="M107 342L135 317" />, number: [121, 330] },
  REAR_RIGHT_BELT: { of: "car", shape: <path d="M213 342L185 317" />, number: [199, 330] },
  BONNET: { of: "car", shape: <path d="M106 150C108 116 112 90 120 66C140 61 180 61 200 66C208 90 212 116 214 150C186 142 134 142 106 150Z" />, number: [160, 106] },
};
const ALL = Object.keys(PARTS) as CrashPart[];
const AIRBAGS = ALL.filter((part) => /AIRBAG|CURTAIN/.test(part));
const isStroke = (part: CrashPart): boolean => /BELT|COLUMN|BONNET/.test(part);

/** The strap of each seat; in the middle of the back none is ever drawn tight. */
const STRAPS: Record<CrashSeat, ReactElement> = {
  DRIVER: PARTS.DRIVER_BELT.shape,
  PASSENGER: PARTS.PASSENGER_BELT.shape,
  REAR_LEFT: PARTS.REAR_LEFT_BELT.shape,
  REAR_MIDDLE: <path d="M147 343L173 317" />,
  REAR_RIGHT: PARTS.REAR_RIGHT_BELT.shape,
};
const isFront = (seat: CrashSeat): boolean => seat === "DRIVER" || seat === "PASSENGER";

/** Where the body was hit: the dent, and the arrow to it - its tip, how long it is, and which way it comes from. */
const HITS: Record<CrashFrom, { dent: string; isMirrored?: boolean; tip: Point; far: number; turn: number }> = {
  FRONT: { dent: "M108 49.5C130 44.5 190 44.5 212 49.5", tip: [160, 42], far: 44, turn: 0 },
  FRONT_LEFT: { dent: "M140 44.6C112 46 96 52 85 68C77 81 74.5 97 73.6 116", tip: [82, 60], far: 62, turn: -0.33 },
  FRONT_RIGHT: { dent: "M140 44.6C112 46 96 52 85 68C77 81 74.5 97 73.6 116", isMirrored: true, tip: [238, 60], far: 62, turn: 0.33 },
  LEFT: { dent: "M73.2 200C73.6 232 73.4 262 73 296", tip: [68, 248], far: 34, turn: -Math.PI / 2 },
  RIGHT: { dent: "M73.2 200C73.6 232 73.4 262 73 296", isMirrored: true, tip: [252, 248], far: 34, turn: Math.PI / 2 },
  REAR: { dent: "M104 433C130 437 190 437 216 433", tip: [160, 443], far: 44, turn: Math.PI },
  REAR_LEFT: { dent: "M140 435.5C112 435 90 429 81 412C76 400 73.4 384 72.6 364", tip: [83, 418], far: 62, turn: Math.PI + 0.33 },
  REAR_RIGHT: { dent: "M140 435.5C112 435 90 429 81 412C76 400 73.4 384 72.6 364", isMirrored: true, tip: [237, 418], far: 62, turn: Math.PI - 0.33 },
};
/** An arrow from `far` away to its tip. */
function arrow(tip: Point, far: number, turn: number): string {
  const [x, y] = laid(tip);
  const [c, s] = [Math.cos(turn), Math.sin(turn)];
  const at = (along: number, beside: number) => `${(x + along * c - beside * s).toFixed(1)} ${(y + along * s + beside * c).toFixed(1)}`;
  return `M${[at(0, 0), at(24, -15), at(24, -6), at(far, -6), at(far, 6), at(24, 6), at(24, 15)].join("L")}Z`;
}

const Seat = ({ x }: { x: number }) => (
  <g transform={`translate(${x} 0)`}>
    <rect className="seat" x="-22" y="246" width="44" height="44" rx="9" />
    <rect className="seat" x="-23" y="284" width="46" height="17" rx="7" />
    <rect className="seat" x="-11" y="299" width="22" height="9" rx="4" />
  </g>
);

export interface CarAboveProps {
  /** The hit that is looked at; none where the block remembers none, or has not told yet. */
  crash: Crash | undefined;
  /** On which side the driver sits: where it is not known, what is the driver's or the passenger's is not drawn. */
  driver: CrashSide | null;
  /** There are no seats behind the two. */
  isTwoSeater?: boolean;
}

export function CarAbove({ crash, driver, isTwoSeater = false }: CarAboveProps) {
  const isDrawn = (of: "front" | "car"): boolean => of === "car" || driver !== null;
  const fired = (crash?.fired ?? []).map(({ part }) => part);
  const isThere = (seat: CrashSeat): boolean => (isFront(seat) ? driver !== null : !isTwoSeater);
  const fastened = (crash?.belts ?? []).filter(({ seat, isOn }) => isOn === true && isThere(seat)).map(({ seat }) => seat);
  const hit = crash?.from == null ? null : HITS[crash.from];
  /** What belongs to the car, and what goes with its driver to the other side. */
  const sides = (drawn: (of: "front" | "car") => ReactElement[]) => (
    <>
      {drawn("car")}
      {driver === null ? null : <g transform={driver === "RIGHT" ? MIRRORED : undefined}>{drawn("front")}</g>}
    </>
  );
  const shapes = (parts: readonly CrashPart[]) => (of: "front" | "car") => parts.filter((part) => PARTS[part].of === of).map((part) => <g key={part}>{PARTS[part].shape}</g>);
  return (
    <svg className="crcar" viewBox="-16 38 508 244" aria-hidden="true">
      <g transform={LAID}>
        <g className="wheel">
          <Both d="M68 92h10v44h-10a5 5 0 0 1-5-5v-34a5 5 0 0 1 5-5Z" />
          <Both d="M68 330h10v44h-10a5 5 0 0 1-5-5v-34a5 5 0 0 1 5-5Z" />
        </g>
        <g className="body">
          <Both d="M74 170L58 164C51 162 48 169 52 175L74 184Z" />
          <path d="M160 44C196 44 222 50 235 68C244 82 246 104 247 128C248 190 246 250 248 330C248 372 246 396 239 412C230 430 202 436 160 436C118 436 90 430 81 412C74 396 72 372 72 330C74 250 72 190 73 128C74 104 76 82 85 68C98 50 124 44 160 44Z" />
        </g>
        <g className="glass">
          <path d="M90 160C112 138 208 138 230 160L217 199C196 189 124 189 103 199Z" />
          <path d="M100 356C120 366 200 366 220 356L229 391C204 404 116 404 91 391Z" />
        </g>
        <g className="line">
          <path d="M103 199C124 189 196 189 217 199L220 356C200 366 120 366 100 356Z" />
          <Both d="M99 152C100 116 105 86 113 60" />
          <Both d="M85 170L98 203L95 352L84 384" />
          <Both d="M88 78C93 66 103 58 117 54L113 64C104 67 97 73 92 83Z" />
          <Both d="M80 404C84 419 93 427 106 431L107 421C99 417 93 410 91 399Z" />
          <path d="M104 211C128 202 192 202 216 211" />
        </g>
        <Seat x={126} />
        <Seat x={194} />
        {isTwoSeater ? null : (
          <>
            <rect className="seat" x="102" y="314" width="116" height="26" rx="8" />
            <rect className="seat" x="101" y="335" width="118" height="14" rx="6" />
            <path className="fold" d="M140.5 316v31M179.5 316v31" />
          </>
        )}
        <g className="rim">{sides((of) => (of === "front" ? [<g key="rim">{PARTS.STEERING_COLUMN.shape}</g>] : []))}</g>
        <g className="bag">{sides(shapes(AIRBAGS.filter((part) => !fired.includes(part))))}</g>
        <g className="strap">{sides((of) => fastened.filter((seat) => isFront(seat) === (of === "front")).map((seat) => <g key={seat}>{STRAPS[seat]}</g>))}</g>
        <g className="tight">{sides(shapes(fired.filter(isStroke)))}</g>
        <g className="bag on">{sides(shapes(fired.filter((part) => !isStroke(part))))}</g>
        {hit === null ? null : <path className="dent" transform={hit.isMirrored ? MIRRORED : undefined} d={hit.dent} />}
      </g>
      {hit === null ? null : <path className="blow" d={arrow(hit.tip, hit.far, hit.turn)} />}
      {fired.map((part, order) => {
        const { of, number } = PARTS[part];
        if (!isDrawn(of)) return null;
        const [x, y] = laid(of === "front" && driver === "RIGHT" ? mirrored(number) : number);
        return (
          <g className="no" key={part}>
            <circle cx={x} cy={y} r="12.5" />
            <text x={x} y={y + 7} textAnchor="middle" className={order > 8 ? "two" : undefined}>
              {order + 1}
            </text>
          </g>
        );
      })}
    </svg>
  );
}
