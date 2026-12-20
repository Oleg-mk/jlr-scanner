import { memo, type CSSProperties } from "react";
import { decimalText, t } from "../i18n";
import { decimalsOf, withDecimals } from "../liveFormat";
import {
  limitKey,
  numberOf,
  starterFor,
  toneFor,
  type LimitTone,
  type LiveLimits,
} from "../liveLimits";
import type { LiveReadValue } from "../liveRead";
import { parameterName, stateName } from "../parameterNames";
import { grouped, unitLabel, withUnit } from "../units";

/**
 * The instrument panel of a live run, after the car's own cluster: the
 * speedometer on the left, the tachometer on the right, and between them
 * the screen a cluster gives to what matters now. Here that screen holds
 * whatever has crossed a limit the person set, and while nothing has, the
 * readings a mechanic looks at first — coolant, supply voltage, oil,
 * intake air. Under them the mileage, what the gearbox says and the outside
 * temperature, each when there is one (the owner, 2026-09-17).
 *
 * The panel is the one ProwlOne DX draws (the owner, 2026-12-20); its art -
 * the face, the needle, the landscape behind - lies in `apps/look/dash`, and
 * its paint in the look. A speed dial of 280 km/h and an engine's of
 * 8 000 rpm, red from 7 000: an instrument's drawing, not a threshold of
 * ours. The needle rests at zero while nothing is read. The middle of a dial
 * is its switch: the two parameters are read on every round unless the
 * person takes one out (the owner, 2026-09-19). An arc inside the graduation
 * is the person's own limit, amber for the warning and red for the alarm;
 * the application states no threshold of its own (ADR-0020, amendment of
 * 2026-09-17).
 */

/** A dial's parameter as the set holds it: read on every round, or not. */
export interface DialControl {
  reading: boolean;
  /** While a run is on, the set is fixed, and so is the switch. */
  disabled: boolean;
  onToggle: () => void;
}

export interface DashboardDials {
  speed: DialControl | null;
  engine: DialControl | null;
}

/** The highest running total the mileage read found, in its own unit. */
export interface Odometer {
  value: number;
  unit: string | null;
}

interface LiveDashboardProps {
  values: LiveReadValue[];
  limits: Record<string, LiveLimits>;
  /** The two dials' parameters, where the survey names them. */
  dials?: DashboardDials;
  odometer?: Odometer | null;
}

/** What a mechanic looks at first, in that order. */
const KEY_READINGS: RegExp[] = [
  /coolant/i,
  /battery voltage|control module voltage|module voltage|supply voltage/i,
  /oil temperature/i,
  /oil pressure/i,
  /intake air|air intake|charge air/i,
  /fuel rail pressure|fuel pressure/i,
  /boost|manifold absolute pressure/i,
  /transmission.*temperature|gearbox.*temperature|fluid temperature/i,
];

/**
 * What the gearbox says, as the library names it: the gear the transmission
 * is in, and the selector's position beside it where a module reads one.
 * A transfer case or a park brake also speaks of gears; those are not it.
 */
const GEAR = /transmission current gear|current gear|gear commanded|gear engaged|engaged gear|actual gear|gear position|^gear information$/i;
const SELECTOR = /selector lever|lever position|transmission range|shift lever|gear selector|selected gear/i;
const NOT_THE_GEARBOX = /centre differential|center differential|park brake|transfer/i;

function effective(value: LiveReadValue, limits: Record<string, LiveLimits>): LiveLimits | undefined {
  return limits[limitKey(value)] ?? starterFor(value) ?? undefined;
}

/** A parameter that only mentions the quantity - a timeout log, a threshold - is not the quantity. */
const NOT_THE_READING = /log|timeout|event|threshold|limit|maximum|minimum|request|target|desired/i;

/**
 * The watched value a dial reads: the parameter named for the quantity
 * itself first ("Vehicle speed"), then one that carries the name without
 * being a log or a threshold about it, then any of the unit at all.
 */
function gaugeValue(values: LiveReadValue[], unit: string, pattern: RegExp): LiveReadValue | null {
  const ofUnit = values.filter((value) => value.unit === unit);
  return (
    ofUnit.find((value) => pattern.test(value.name) && !NOT_THE_READING.test(value.name)) ??
    ofUnit.find((value) => pattern.test(value.name)) ??
    ofUnit[0] ??
    null
  );
}

/** The reading as the table shows it: the number with its unit, a named state, or the raw count. */
function reading(value: LiveReadValue): string {
  if (value.value !== null) return withUnit(decimalText(value.value), value.unit);
  const state = stateName(value.state, value.stateTexts);
  if (state !== null) return state;
  return value.raw !== null ? String(value.raw) : "—";
}

/** The reading without its unit: what fits a dial's window. */
function short(value: LiveReadValue): string {
  const state = stateName(value.state, value.stateTexts);
  if (state !== null) return state;
  if (value.value !== null) return decimalText(value.value);
  return value.raw !== null ? String(value.raw) : "—";
}

function gearboxText(values: LiveReadValue[]): string | null {
  const speaksOfIt = (pattern: RegExp) => (value: LiveReadValue) =>
    pattern.test(value.name) && !NOT_THE_GEARBOX.test(value.name);
  const selector = values.find(speaksOfIt(SELECTOR)) ?? null;
  const gear = values.find(speaksOfIt(GEAR)) ?? null;
  const parts = [selector, gear]
    .filter((value): value is LiveReadValue => value !== null)
    .map(short);
  return parts.length > 0 ? parts.join(" · ") : null;
}

/** What the run has seen of it, where it has moved at all. */
function seen(value: LiveReadValue): string | null {
  const { minimum, maximum } = value;
  if (minimum === null || maximum === null || minimum === maximum) return null;
  const decimals = decimalsOf(value.value);
  return t("over the run {low} … {high}", {
    low: withDecimals(minimum, decimals),
    high: withDecimals(maximum, decimals),
  });
}

/** What a dial is marked with, in the unit it reads. */
interface DialScale {
  max: number;
  minor: number;
  mid: number;
  /** A figure stands at every one of these, and a large one at every `big`. */
  major: number;
  big: number;
  /** The figures are the value over this: 1 000 for a tachometer marked 0…8. */
  per: number;
  /** The graduation is red from here on. */
  red?: number;
  /** Single red strokes: the two speeds a town is driven at. */
  marks?: number[];
}

const SPEED: DialScale = { max: 280, minor: 2.5, mid: 10, major: 20, big: 40, per: 1, marks: [30, 50] };
const ENGINE: DialScale = { max: 8000, minor: 100, mid: 500, major: 1000, big: 1000, per: 1000, red: 7000 };

/**
 * A dial is drawn 280 across and stands at 320, where its figures are the
 * look's own sizes of type; it sweeps three quarters of a turn.
 */
const SIZE = 320;
const CENTRE = SIZE / 2;
const DRAWN = SIZE / 280;
const SWEEP = 270;
const START = -135;

function sweepOf(value: number, max: number): number {
  return SWEEP * Math.min(1.01, Math.max(0, value / max));
}

function point(radius: number, degrees: number): { x: string; y: string } {
  const turn = (degrees * Math.PI) / 180;
  return {
    x: (CENTRE + radius * DRAWN * Math.sin(turn)).toFixed(2),
    y: (CENTRE - radius * DRAWN * Math.cos(turn)).toFixed(2),
  };
}

function arc(radius: number, from: number, to: number): string {
  const start = point(radius, START + from);
  const end = point(radius, START + to);
  const r = (radius * DRAWN).toFixed(2);
  return `M ${start.x} ${start.y} A ${r} ${r} 0 ${to - from > 180 ? 1 : 0} 1 ${end.x} ${end.y}`;
}

const isOn = (value: number, step: number) => Math.abs(value / step - Math.round(value / step)) < 1e-6;

/** The graduation and the figures: the same for a whole run, so drawn once. */
const DialFace = memo(function DialFace({ scale, unit }: { scale: DialScale; unit: string }) {
  const strokes: Array<{ at: number; kind: "major" | "mid" | "minor" | "mark" }> = [];
  for (let step = 0; step <= Math.round(scale.max / scale.minor); step += 1) {
    const at = step * scale.minor;
    strokes.push({ at, kind: isOn(at, scale.major) ? "major" : isOn(at, scale.mid) ? "mid" : "minor" });
  }
  for (const at of scale.marks ?? []) strokes.push({ at, kind: "mark" });
  const from = { major: 121, mid: 126, minor: 130, mark: 126 };
  const isRed = (at: number) => scale.red !== undefined && at >= scale.red;
  const figures: number[] = [];
  for (let at = 0; at <= scale.max; at += scale.major) figures.push(at);
  return (
    <>
      {strokes.map(({ at, kind }) => {
        const degrees = START + sweepOf(at, scale.max);
        const inner = point(from[kind], degrees);
        const outer = point(136, degrees);
        return (
          <line
            key={`${kind}-${at}`}
            className={`dial__stroke dial__stroke--${kind}${isRed(at) ? " dial__stroke--red" : ""}`}
            x1={inner.x}
            y1={inner.y}
            x2={outer.x}
            y2={outer.y}
          />
        );
      })}
      {figures.map((at) => {
        const spot = point(101, START + sweepOf(at, scale.max));
        const size = isOn(at, scale.big) ? "" : " dial__figure--small";
        return (
          <text key={at} className={`dial__figure${size}${isRed(at) ? " dial__figure--red" : ""}`} x={spot.x} y={spot.y}>
            {at / scale.per}
          </text>
        );
      })}
      <text className="dial__scale" x={CENTRE} y={(CENTRE - 101 * DRAWN + 20).toFixed(2)}>
        {unit}
      </text>
    </>
  );
});

interface DialProps {
  /** What the dial shows, as the table names it. */
  name: string;
  value: LiveReadValue | null;
  scale: DialScale;
  scaleLabel: string;
  unit: string;
  limits: LiveLimits | undefined;
  /** The dial's switch, where the survey names its parameter. */
  control: DialControl | null;
}

function Dial({ name, value, scale, scaleLabel, unit, limits, control }: DialProps) {
  const number = value === null ? null : numberOf(value);
  const { max } = scale;
  const warnFrom = limits?.warnHigh ?? null;
  const alarmFrom = limits?.alarmHigh ?? null;
  const tone: LimitTone = toneFor(number, limits);
  const shown = number === null ? "—" : withDecimals(number, 0);
  // The needle rests at zero while nothing is read.
  const sweep = sweepOf(number ?? 0, max);
  const standing = value === null ? (control?.reading ? t("in the set") : t("not watched")) : unit;
  const middle = (
    <>
      <span className="dial__value">{shown}</span>
      <span className="dial__standing">{standing}</span>
    </>
  );
  return (
    <div className={`dial dial--${tone}`}>
      <svg
        className="dial__face"
        viewBox={`0 0 ${SIZE} ${SIZE}`}
        role="img"
        aria-label={`${name}: ${shown} ${value === null ? "" : unit}`.trim()}
      >
        <DialFace scale={scale} unit={scaleLabel} />
        {warnFrom !== null && warnFrom < max ? (
          <path
            className="dial__limit dial__limit--warn"
            d={arc(117, sweepOf(warnFrom, max), sweepOf(Math.min(alarmFrom ?? max, max), max))}
          />
        ) : null}
        {alarmFrom !== null && alarmFrom < max ? (
          <path className="dial__limit dial__limit--alarm" d={arc(117, sweepOf(alarmFrom, max), SWEEP)} />
        ) : null}
      </svg>
      <div className="dial__trail" style={{ "--dial-sweep": `${sweep.toFixed(1)}deg` } as CSSProperties} />
      <div className="dial__needle" style={{ transform: `rotate(${(START + sweep).toFixed(1)}deg)` }} />
      {control === null ? (
        <div className="dial__middle" title={name}>
          {middle}
        </div>
      ) : (
        <button
          type="button"
          className="dial__middle"
          aria-label={name}
          aria-pressed={control.reading}
          disabled={control.disabled}
          title={`${name}. ${
            control.reading
              ? t("Read on every round; click to leave it out.")
              : t("Not read; click to read it on every round.")
          }`}
          onClick={control.onToggle}
        >
          {middle}
        </button>
      )}
    </div>
  );
}

export function LiveDashboard({
  values,
  limits,
  dials = { speed: null, engine: null },
  odometer = null,
}: LiveDashboardProps) {
  const speed = gaugeValue(values, "kph", /^vehicle speed|^road speed/i);
  const engine = gaugeValue(values, "rpm", /^engine speed/i);
  const onDials = new Set(
    [speed, engine].filter((value): value is LiveReadValue => value !== null).map(limitKey),
  );
  const rest = values.filter((value) => !onDials.has(limitKey(value)) && numberOf(value) !== null);
  // What has crossed a limit the person set, alarms before warnings.
  const crossed = rest
    .map((value) => ({ value, tone: toneFor(numberOf(value), effective(value, limits)) }))
    .filter((entry) => entry.tone === "alarm" || entry.tone === "warn")
    .sort((a, b) => (a.tone === b.tone ? 0 : a.tone === "alarm" ? -1 : 1))
    .slice(0, 4);
  // While nothing has: what a mechanic looks at first, then whatever else is read.
  const key: LiveReadValue[] = [];
  for (const pattern of KEY_READINGS) {
    const found = rest.find((value) => pattern.test(value.name) && !key.includes(value));
    if (found !== undefined) key.push(found);
  }
  for (const value of rest) {
    if (key.length >= 4) break;
    if (!key.includes(value)) key.push(value);
  }
  const cells =
    crossed.length > 0
      ? crossed
      : key.slice(0, 4).map((value) => ({ value, tone: "none" as LimitTone }));
  const ambient =
    values.find((value) => value.unit === "degC" && /ambient|outside/i.test(value.name)) ?? null;
  // The odometer: the total a run reads, else the highest the mileage read found.
  const total =
    values.find((value) => value.unit === "km" && /total distance|odometer|mileage/i.test(value.name)) ??
    null;
  const odometerText =
    total !== null
      ? reading(total)
      : odometer !== null
        ? withUnit(grouped(odometer.value), odometer.unit)
        : null;
  const gearbox = gearboxText(values);

  const under = [
    { word: t("Mileage"), text: odometerText },
    { word: t("Gearbox"), text: gearbox },
    {
      word: ambient === null ? "" : parameterName(ambient.name, ambient.nameTexts),
      text: ambient === null ? null : reading(ambient),
    },
  ].filter((entry) => entry.text !== null);

  return (
    <section className="cluster-frame" aria-label={t("Instrument panel")}>
      <div className="cluster by-night">
        <Dial
          name={speed === null ? t("Vehicle speed") : parameterName(speed.name, speed.nameTexts)}
          value={speed}
          scale={SPEED}
          scaleLabel={unitLabel("kph")}
          unit={unitLabel("kph")}
          limits={speed === null ? undefined : effective(speed, limits)}
          control={dials.speed}
        />
        <div className={`cluster__screen${cells.length > 2 ? " cluster__screen--many" : ""}`}>
          <h3 className={crossed.length > 0 ? "cluster__title" : "visually-hidden"}>
            {crossed.length > 0 ? t("Out of limits") : t("Key readings")}
          </h3>
          {cells.length > 0 ? (
            <dl className="cluster__cells">
              {cells.map(({ value, tone }) => {
                const name = parameterName(value.name, value.nameTexts);
                return (
                  <div className={`stat stat--${tone}`} key={limitKey(value)}>
                    <dt className="eyebrow" title={name}>
                      {name}
                    </dt>
                    <dd className="stat__value">{reading(value)}</dd>
                    <dd className="stat__note">{seen(value)}</dd>
                  </div>
                );
              })}
            </dl>
          ) : (
            <p className="cluster__empty">{t("Nothing is being read yet.")}</p>
          )}
          {under.length > 0 ? (
            <dl className="cluster__under">
              {under.map(({ word, text }) => (
                <div key={word}>
                  <dt className="eyebrow">{word}</dt>
                  <dd>{text}</dd>
                </div>
              ))}
            </dl>
          ) : null}
        </div>
        <Dial
          name={engine === null ? t("Engine speed") : parameterName(engine.name, engine.nameTexts)}
          value={engine}
          scale={ENGINE}
          scaleLabel={t("rpm × 1000")}
          unit={unitLabel("rpm")}
          limits={engine === null ? undefined : effective(engine, limits)}
          control={dials.engine}
        />
      </div>
    </section>
  );
}
