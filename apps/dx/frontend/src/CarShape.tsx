import { CABIN, MIRRORED } from "./carPlaces";
import type { CarSide } from "./contracts.generated";

/** The car from above, which «Аварії» and «Сигналізація» draw on: any car, and what is not of this one is only outlined. */

const Both = ({ d }: { d: string }) => (
  <>
    <path d={d} />
    <path transform={MIRRORED} d={d} />
  </>
);

export const STEERING_WHEEL = <ellipse cx="126" cy="221" rx="17" ry="5.5" />;

const Seat = ({ x }: { x: number }) => (
  <g transform={`translate(${x} 0)`}>
    <rect className="seat" x="-22" y="246" width="44" height="44" rx="9" />
    <rect className="seat" x="-23" y="284" width="46" height="17" rx="7" />
    <rect className="seat" x="-11" y="299" width="22" height="9" rx="4" />
  </g>
);

export interface CarShapeProps {
  /** On which side the driver sits; no steering wheel is drawn where it is not known. */
  driver: CarSide | null;
  /** There are no seats behind the two. */
  isTwoSeater: boolean;
  /** It was rocked: that shows by its wheels. */
  isRocked?: boolean;
}

export const CarShape = ({ driver, isTwoSeater, isRocked = false }: CarShapeProps) => (
  <>
    <g className={isRocked ? "wheel on" : "wheel"}>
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
      <path d={CABIN} />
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
    {driver === null ? null : (
      <g className="rim" transform={driver === "RIGHT" ? MIRRORED : undefined}>
        {STEERING_WHEEL}
      </g>
    )}
  </>
);
