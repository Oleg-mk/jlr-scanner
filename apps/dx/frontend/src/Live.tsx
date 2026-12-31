import { Fragment, memo, useLayoutEffect, useMemo, useRef, useState, type CSSProperties, type KeyboardEvent, type PointerEvent } from "react";
import { CauseLines } from "./CauseLines";
import type { ModuleSurveyEntry, ReadableIdentifierSummary } from "./contracts.generated";
import { firstTime, lastTime, type InShort } from "./faultTimes";
import {
  blockOffers,
  ENGINE_BLOCKS,
  isSet,
  MARKS,
  missingText,
  MOST,
  numberOf,
  numberText,
  offersOf,
  onTiles,
  parameterName,
  partsOf,
  readableOf,
  roomFor,
  roomIn,
  sectionsOf,
  titlesOf,
  unitWord,
  valuesOf,
  valueText,
  widened,
  WINDOW,
  type LiveState,
  type NameTables,
  type Offer,
  type Section,
} from "./liveView";
import { mileageOf } from "./mileageTable";
import { Empty, Head, type Go } from "./parts";
import { unitText } from "./sayings";
import type { SessionState } from "./session";
import { ANSWERED, type Fault, type View } from "./view";
import { counts, fixed, language, T, whole, type Language } from "./words";

export interface LiveProps {
  state: SessionState;
  view: View;
  go: Go;
  /** The block whose parameters are offered beside, and what is searched for among them. */
  block: string | null;
  onBlock: (block: string) => void;
  query: string;
  onQuery: (query: string) => void;
  onChoose: (key: string, on: boolean) => void;
  onMark: (kind: "tiles" | "chart", key: string, on: boolean) => void;
  onToggle: () => void;
  /** The code is put away, and the usual values are back. */
  onPutAway: () => void;
}

type Namer = (key: string) => string;
const NONE: readonly ReadableIdentifierSummary[] = [];

// ------------------------------------------------------------------ the instrument panel

// The two dials, drawn to an instrument's scale (280 km/h, 8 000 rpm, red from 7 000): our own faces in the
// spirit of the car's (the owner, 2026-12-09), drawn at 280 and scaled to 320 so the type stays the page's.
const DS = 320;
const DC = DS / 2;
const DK = DS / 280;
const dr = (r: number) => (r * DK).toFixed(2);
type DialKind = "speed" | "rpm";
const ART: Record<DialKind, { max: number; minor: number; mid: number; major: number; big: number; marks: number[]; per: number; red: number | null }> = {
  speed: { max: 280, minor: 2.5, mid: 10, major: 20, big: 40, marks: [30, 50], per: 1, red: null },
  rpm: { max: 8000, minor: 100, mid: 500, major: 1000, big: 1000, marks: [], per: 1000, red: 7000 },
};
const dialDeg = (x: number, max: number) => -135 + (270 * x) / max;
function dialPt(deg: number, r: number): [string, string] {
  const t = (deg * Math.PI) / 180;
  return [(DC + r * DK * Math.sin(t)).toFixed(2), (DC - r * DK * Math.cos(t)).toFixed(2)];
}
const onStep = (x: number, step: number) => Math.abs(x / step - Math.round(x / step)) < 1e-6;

const Face = memo(function Face({ kind, unit }: { kind: DialKind; unit: string }) {
  const a = ART[kind];
  const id = (part: string) => `${part}-${kind}`;
  const tick = (x: number, r1: number, color: string, width: number, kind = "tick") => {
    const deg = dialDeg(x, a.max);
    const [x1, y1] = dialPt(deg, r1);
    const [x2, y2] = dialPt(deg, 136);
    return <line key={`${kind}-${x}`} x1={x1} y1={y1} x2={x2} y2={y2} stroke={color} strokeWidth={width} />;
  };
  const red = (x: number, from: "at" | "past") => a.red !== null && (from === "at" ? x >= a.red : x > a.red);
  const ticks = [];
  for (let x = 0; x <= a.max + 1e-6; x += a.minor) {
    ticks.push(
      onStep(x, a.major)
        ? tick(x, 121, red(x, "at") ? "#e0242a" : "#ececec", 2.6)
        : onStep(x, a.mid)
          ? tick(x, 126, red(x, "past") ? "#b51c21" : "#8f9293", 1.4)
          : tick(x, 130, red(x, "past") ? "#8e1a1e" : "#5b5e60", 1),
    );
  }
  for (const x of a.marks) ticks.push(tick(x, 126, "#e0242a", 2, "mark"));
  const figures = [];
  for (let x = 0; x <= a.max + 1e-6; x += a.major) {
    const big = onStep(x, a.big);
    const [fx, fy] = dialPt(dialDeg(x, a.max), 101);
    figures.push(
      <text key={x} className={big ? undefined : "low"} x={fx} y={fy} fontSize={big ? 20 : 14} fill={red(x, "at") ? "#e0242a" : big ? "#f2f2f2" : "#8d8f90"}>
        {x / a.per}
      </text>,
    );
  }
  const ring = (r: string, rest: Record<string, string | number>) => <circle cx={DC} cy={DC} r={r} {...rest} />;
  return (
    <svg className="face" viewBox={`0 0 ${DS} ${DS}`} aria-hidden="true">
      <defs>
        <radialGradient id={id("dbz")} cx="50%" cy="50%" r="50%">
          <stop offset=".82" stopColor="#1e2021" />
          <stop offset=".96" stopColor="#2b2d2e" />
          <stop offset="1" stopColor="#141516" />
        </radialGradient>
        <pattern id={id("dst")} width="4" height="4" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
          <rect width="4" height="4" fill="#18191a" />
          <rect width="1.4" height="4" fill="#202122" />
        </pattern>
        <radialGradient id={id("dsh")} cx={DC} cy={DC} r={dr(88)} gradientUnits="userSpaceOnUse">
          <stop offset=".82" stopColor="#000" stopOpacity="0" />
          <stop offset=".83" stopColor="#000" stopOpacity=".7" />
          <stop offset="1" stopColor="#000" stopOpacity="0" />
        </radialGradient>
        <radialGradient id={id("ddc")} cx="50%" cy="42%" r="60%">
          <stop offset="0" stopColor="#17181a" />
          <stop offset="1" stopColor="#0e0f10" />
        </radialGradient>
      </defs>
      {ring((DC - 0.5).toFixed(2), { fill: "none", stroke: "#b88645", strokeWidth: 1 })}
      {ring(dr(138), { fill: `url(#${id("dbz")})` })}
      {ring(dr(121), { fill: `url(#${id("dst")})` })}
      {ring(dr(121), { fill: "none", stroke: "#0c0d0d", strokeWidth: 1.5 })}
      {ring(dr(88), { fill: `url(#${id("dsh")})` })}
      {ring(dr(73), { fill: `url(#${id("ddc")})` })}
      <g>{ticks}</g>
      <g className="figs" textAnchor="middle" dominantBaseline="central">
        {figures}
        <text className="unit" x={DC} y={(DC - 101 * DK + 20).toFixed(2)} fontSize={12} fill="#a7a9aa">
          {unit}
        </text>
      </g>
    </svg>
  );
});

/** The pointer: red, from the rim inward, lit along its middle. */
function Needle({ kind }: { kind: DialKind }) {
  const o = DC - 137 * DK;
  const i = DC - 74 * DK;
  const w = 3.7 * DK;
  const n = 0.9 * DK;
  const points = [
    [DC - w, o],
    [DC + w, o],
    [DC + n, i],
    [DC - n, i],
  ]
    .map(([x, y]) => `${x.toFixed(2)},${y.toFixed(2)}`)
    .join(" ");
  return (
    <>
      <defs>
        <linearGradient id={`dnd-${kind}`} x1="0" x2="1">
          <stop offset="0" stopColor="#8a0b0f" />
          <stop offset=".5" stopColor="#ff3a3a" />
          <stop offset="1" stopColor="#8a0b0f" />
        </linearGradient>
      </defs>
      <polygon points={points} fill={`url(#dnd-${kind})`} />
    </>
  );
}

/** Behind the panel a dark landscape of our own: a sky, low hills at a third of the height, the plain, a fine grain. */
const Landscape = memo(function Landscape() {
  return (
    <svg className="cl-bg" viewBox="0 0 1600 600" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
      <defs>
        <linearGradient id="clsky" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#252a31" />
          <stop offset="1" stopColor="#4a515a" />
        </linearGradient>
        <linearGradient id="clgnd" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#2a2d30" />
          <stop offset=".22" stopColor="#1b1d1f" />
          <stop offset="1" stopColor="#0b0c0d" />
        </linearGradient>
        <filter id="clgrain">
          <feTurbulence type="fractalNoise" baseFrequency=".9" numOctaves={2} stitchTiles="stitch" />
          <feColorMatrix values="0 0 0 0 1 0 0 0 0 1 0 0 0 0 1 0 0 0 .06 0" />
        </filter>
      </defs>
      <rect width="1600" height="205" fill="url(#clsky)" />
      <path
        d="M0 205 L90 203 L150 197 L205 192 L240 194 L268 186 L300 190 L330 198 L380 199 L430 195 L470 199 L540 203 L640 204 L1600 205 Z"
        fill="#3a414a"
        opacity=".85"
      />
      <path d="M820 205 L900 201 L980 199 L1060 202 L1200 200 L1320 203 L1600 204 L1600 205 Z" fill="#454c55" opacity=".6" />
      <rect y="205" width="1600" height="395" fill="url(#clgnd)" />
      <rect width="1600" height="600" filter="url(#clgrain)" />
    </svg>
  );
});

/** A dial: the needle moves to each value read and rests at zero when nothing is; no caption under it («масло масляне»). */
function Dial({ kind, live }: { kind: DialKind; live: LiveState }) {
  const key = live.dial[kind];
  const on = key !== null && live.set.includes(key);
  const number = on ? numberOf(live.kept[key]?.value) : null;
  const art = ART[kind];
  const angle = -135 + 270 * Math.max(0, Math.min(1.01, (number ?? 0) / art.max));
  const fast = kind === "speed";
  const unit = unitWord(fast ? "kph" : "rpm");
  const name = T(fast ? "Швидкість автомобіля" : "Частота обертання двигуна");
  const say =
    key === null
      ? T("{name} — немає в даних", { name })
      : `${name}: ${number === null ? T("не читається") : `${fixed(number, 0)} ${unit}`}`;
  return (
    <div className="cl-dial">
      <div className="dial" role="img" aria-label={say}>
        <Face kind={kind} unit={fast ? unit : `${unit} ×1000`} />
        <div className="comet" style={{ "--a": `${(angle + 135).toFixed(1)}deg` } as CSSProperties} />
        <svg className="arm" viewBox={`0 0 ${DS} ${DS}`} aria-hidden="true" style={{ transform: `rotate(${angle.toFixed(1)}deg)` }}>
          <Needle kind={kind} />
        </svg>
        <div className="mid">
          <b>{number === null ? "—" : fixed(number, 0)}</b>
          <i>{unit}</i>
        </div>
      </div>
    </div>
  );
}

/** What a row shows for its value: the reading, or why there is none. */
function shownOf(live: LiveState, key: string): string {
  const { block, identifier } = partsOf(key);
  const entry = live.entries.find((one) => one.ecuFamily === block && one.identifier === identifier);
  return missingText(entry) ?? valueText(live.kept[key]?.value);
}

function Tiles({ live, titles }: { live: LiveState; titles: Record<string, string> }) {
  const shown = live.tiles.filter((key) => live.set.includes(key));
  const names = onTiles(shown, titles);
  return (
    <>
      {shown.map((key) => {
        const kept = live.kept[key];
        const value = kept?.value ?? null;
        const small =
          numberOf(value) !== null && value !== null
            ? [
                kept.min !== null ? T("мін {v}", { v: numberText(kept.min, value) }) : "",
                kept.max !== null ? T("макс {v}", { v: numberText(kept.max, value) }) : "",
              ]
                .filter(Boolean)
                .join(" · ")
            : partsOf(key).block;
        return (
          <div className="stat lvtile" key={key}>
            <div className="eyebrow" title={titles[key]}>
              {names[key]}
            </div>
            <strong>{shownOf(live, key)}</strong>
            <small>{small}</small>
          </div>
        );
      })}
    </>
  );
}

// ------------------------------------------------------------------ the chart

/** A line for each row marked for it over the last minute, each to its own span; a crosshair finds the moment. */
function Chart({ live, titles }: { live: LiveState; titles: Record<string, string> }) {
  const keys = live.chart.filter((key) => live.set.includes(key) && numberOf(live.kept[key]?.value) !== null);
  const [hover, setHover] = useState<{ at: number; by: "pointer" | "key" } | null>(null);
  const chart = useRef<HTMLDivElement>(null);
  const hair = useRef<HTMLDivElement>(null);
  const tip = useRef<HTMLDivElement>(null);
  const t0 = live.t - WINDOW;

  // The moment under the crosshair: every lane's reading nearest to it.
  const want = hover === null ? null : t0 + hover.at * WINDOW;
  const rows: Array<{ key: string; text: string; name: string }> = [];
  let snap: number | null = null;
  if (want !== null) {
    for (const key of keys) {
      const kept = live.kept[key];
      let best: [number, number] | null = null;
      for (const point of kept.hist) if (best === null || Math.abs(point[0] - want) < Math.abs(best[0] - want)) best = point;
      if (best === null || kept.value === null) continue;
      if (snap === null) snap = best[0];
      const unit = unitWord(kept.value.unit);
      rows.push({ key, text: `${numberText(best[1], kept.value)}${unit === "" ? "" : ` ${unit}`}`, name: titles[key] });
    }
  }
  useLayoutEffect(() => {
    const box = chart.current;
    const line = hair.current;
    const note = tip.current;
    if (box === null || line === null || note === null) return;
    const plots = box.querySelectorAll<HTMLElement>(".lplot");
    if (snap === null || plots.length === 0) {
      line.hidden = true;
      note.hidden = true;
      return;
    }
    const whole = box.getBoundingClientRect();
    const first = plots[0].getBoundingClientRect();
    const last = plots[plots.length - 1].getBoundingClientRect();
    const f = Math.max(0, Math.min(1, (snap - t0) / WINDOW));
    const x = first.left - whole.left + f * first.width;
    line.hidden = false;
    line.style.left = `${x}px`;
    line.style.top = `${first.top - whole.top}px`;
    line.style.height = `${last.bottom - first.top}px`;
    note.hidden = false;
    const width = note.offsetWidth;
    note.style.left = `${whole.width - x - 16 >= width ? x + 12 : Math.max(0, x - 12 - width)}px`;
    note.style.top = `${first.top - whole.top}px`;
  });

  if (keys.length === 0) return <div className="empty">{T("Позначте «Графік» біля параметра в таблиці нижче.")}</div>;
  const move = (event: PointerEvent<HTMLDivElement>) => {
    const plot = event.currentTarget.querySelector(".lplot");
    if (plot === null) return;
    const r = plot.getBoundingClientRect();
    setHover({ at: Math.max(0, Math.min(1, (event.clientX - r.left) / r.width)), by: "pointer" });
  };
  const onKeys = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
      event.preventDefault();
      const at = hover?.at ?? 1;
      setHover({ at: Math.max(0, Math.min(1, at + (event.key === "ArrowLeft" ? -1 : 1) / WINDOW)), by: "key" });
    } else if (event.key === "Escape" && hover !== null) setHover(null);
  };
  const ago = snap === null ? 0 : Math.round(live.t - snap);
  return (
    <div
      className="lvchart by-night"
      id="lvchart"
      ref={chart}
      tabIndex={0}
      role="group"
      aria-label={T("Графік за останні 60 секунд: {names}", { names: keys.map((key) => titles[key]).join(", ") })}
      onPointerMove={move}
      onPointerLeave={() => hover?.by === "pointer" && setHover(null)}
      onFocus={(event) => event.target === event.currentTarget && hover === null && setHover({ at: 1, by: "key" })}
      onBlur={(event) => event.target === event.currentTarget && hover?.by === "key" && setHover(null)}
      onKeyDown={onKeys}
    >
      {keys.map((key) => {
        const kept = live.kept[key];
        const value = kept.value;
        const points = kept.hist.filter(([at]) => at >= t0 - 1);
        let lo = Infinity;
        let hi = -Infinity;
        for (const [, x] of points) {
          if (x < lo) lo = x;
          if (x > hi) hi = x;
        }
        if (points.length === 0) {
          lo = 0;
          hi = 0;
        }
        // Each lane to its own span, never so tight that idle noise fills it: a tenth of the value at least,
        // and five steps of its last digit.
        const digits = /\.(\d+)$/.exec(value?.value ?? "")?.[1].length ?? 0;
        const middle = (lo + hi) / 2;
        const half = Math.max(((hi - lo) / 2) * 1.15, Math.abs(middle) * 0.05, 5 * Math.pow(10, -digits));
        const a = middle - half;
        const b = middle + half;
        const y = (x: number) => (1 - (x - a) / (b - a)) * 100;
        const line = points.map(([at, x]) => `${(Math.max(0, (at - t0) / WINDOW) * 600).toFixed(1)},${(y(x) * 0.64).toFixed(1)}`).join(" ");
        const last = points.length > 0 ? points[points.length - 1][1] : null;
        const edge = (x: number) => (value === null ? "—" : numberText(x, value));
        return (
          <div className="lane" key={key}>
            <div className="lname">
              <span title={titles[key]}>{titles[key]}</span>
              <strong>{valueText(value)}</strong>
            </div>
            <div className="lspan" aria-hidden="true">
              <span>{edge(hi)}</span>
              <span>{edge(lo)}</span>
            </div>
            <div className="lplot">
              <svg viewBox="0 0 600 64" preserveAspectRatio="none" aria-hidden="true">
                <path className="lgrid" d="M0 0.5H600M0 32H600M0 63.5H600" />
                {points.length > 1 ? <polyline className="lline" points={line} /> : null}
              </svg>
              {last === null ? null : <i className="ldot" style={{ top: `${y(last).toFixed(1)}%` }} />}
            </div>
          </div>
        );
      })}
      <div className="laxis" aria-hidden="true">
        <span />
        <span />
        <div className="ticks">
          {[60, 45, 30, 15, 0].map((s) => (
            <span key={s} style={{ left: `${((WINDOW - s) / WINDOW) * 100}%` }}>
              {s === 0 ? T("зараз") : `−${s} ${unitWord("s")}`}
            </span>
          ))}
        </div>
      </div>
      <div className="xhair" id="lvxhair" ref={hair} hidden />
      <div className="xtip" id="lvtip" ref={tip} hidden>
        <div className="xtime">{ago <= 0 ? T("зараз") : `−${ago} ${unitWord("s")}`}</div>
        {rows.map((row) => (
          <div className="xrow" key={row.key}>
            <i className="xkey" />
            <strong>{row.text}</strong>
            <span>{row.name}</span>
          </div>
        ))}
      </div>
    </div>
  );
}

// ------------------------------------------------------------------ the table

function Table({ live, sections, mute, onMark, onChoose }: { live: LiveState; sections: Section[]; mute: boolean } & Pick<LiveProps, "onMark" | "onChoose">) {
  const body = useRef<HTMLTableSectionElement>(null);
  if (live.set.length === 0) {
    return (
      <div className="empty">
        {mute
          ? T("Блок двигуна не відповів, тому його обертів, швидкості й температури тут немає. Оберіть інший блок і параметри зі списку.")
          : T("Параметрів ще не вибрано — оберіть блок і параметри зі списку.")}
      </div>
    );
  }
  const full = (list: string[]) => list.filter((key) => live.set.includes(key)).length >= MARKS;
  const tilesFull = full(live.tiles);
  const chartFull = full(live.chart);
  const keys = sections.flatMap(({ rows }) => rows.map(({ key }) => key));
  // Taken out: the focus goes to the next row's cross, or to the search where none is left.
  const drop = (key: string) => {
    const at = keys.indexOf(key);
    onChoose(key, false);
    requestAnimationFrame(() => {
      const crosses = body.current?.querySelectorAll<HTMLButtonElement>(".rm") ?? [];
      const next = crosses[Math.min(at, crosses.length - 1)];
      if (next !== undefined) next.focus();
      else document.querySelector<HTMLInputElement>("#lvq")?.focus();
    });
  };
  const row = ({ key, name }: Section["rows"][number]) => {
    const kept = live.kept[key];
    const value = kept?.value ?? null;
    const number = numberOf(value);
    const tile = live.tiles.includes(key);
    const drawn = live.chart.includes(key);
    const edge = (x: number | null | undefined) => (number !== null && value !== null && x !== null && x !== undefined ? numberText(x, value) : "—");
    return (
      <tr key={key} className={live.code !== null && isSet(value) ? "lvon" : undefined}>
        <td data-l={T("Параметр")} data-b={partsOf(key).block}>
          {name}
        </td>
        <td data-l={T("Блок")}>{partsOf(key).block}</td>
        <td className="num val" data-l={T("Значення")}>
          {shownOf(live, key)}
        </td>
        <td className="num" data-l={T("Мін")}>
          {edge(kept?.min)}
        </td>
        <td className="num" data-l={T("Макс")}>
          {edge(kept?.max)}
        </td>
        <td className="mark" data-l={T("Плитка")}>
          <label className="pickwrap">
            <input
              type="checkbox"
              className="lvmark"
              checked={tile}
              disabled={!tile && tilesFull}
              aria-label={T("Плитка: {name}", { name })}
              onChange={(event) => onMark("tiles", key, event.target.checked)}
            />
          </label>
        </td>
        <td className="mark" data-l={T("Графік")}>
          <label className="pickwrap">
            <input
              type="checkbox"
              className="lvmark"
              checked={drawn}
              disabled={!drawn && (chartFull || (value !== null && number === null))}
              aria-label={T("Графік: {name}", { name })}
              onChange={(event) => onMark("chart", key, event.target.checked)}
            />
          </label>
        </td>
        <td className="mark" data-l="">
          <button className="rm" type="button" aria-label={T("Прибрати: {name}", { name })} onClick={() => drop(key)}>
            ×
          </button>
        </td>
      </tr>
    );
  };
  return (
    <div className="tablewrap">
      <table className="data lvtable stack">
        <thead>
          <tr>
            <th>{T("Параметр")}</th>
            <th>{T("Блок")}</th>
            <th>{T("Значення")}</th>
            <th>{T("Мін")}</th>
            <th>{T("Макс")}</th>
            <th className="mark">{T("Плитка")}</th>
            <th className="mark">{T("Графік")}</th>
            <th className="mark">
              <span className="sr">{T("Прибрати")}</span>
            </th>
          </tr>
        </thead>
        <tbody ref={body}>
          {sections.map(({ title, rows }) => (
            <Fragment key={title ?? ""}>
              {title === null ? null : (
                <tr className="grp">
                  <th colSpan={8} scope="colgroup">
                    {title}
                  </th>
                </tr>
              )}
              {rows.map(row)}
            </Fragment>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function Status({ live, onToggle }: { live: LiveState; onToggle: () => void }) {
  if (live.set.length === 0) return null;
  const reading = live.run && live.halt === null;
  const capped = live.halt === "cap";
  return (
    <>
      {reading ? (
        live.roundMs === null ? null : (
          <span>
            <i className="dot" aria-hidden="true" />
            {T("Оновлюється кожні {s}", { s: `${fixed(Math.max(live.roundMs, 100) / 1000, 1)} ${unitWord("s")}` })}
          </span>
        )
      ) : (
        <span>{T(capped ? "Зупинено через 10 хв" : "Зупинено")}</span>
      )}
      <button className="lvrunbtn" type="button" onClick={onToggle}>
        {T(reading ? "Зупинити" : "Продовжити")}
      </button>
    </>
  );
}

// ------------------------------------------------------------------ the quarter beside

/** The code whose own values are watched: what it says, what may be wrong, when it came, and the way to other parameters. */
function CodeCard({ code, fault, onAdd, onPutAway }: { code: string; fault: Fault | undefined; onAdd: () => void; onPutAway: () => void }) {
  const times: Array<[string, InShort | null]> = fault === undefined ? [] : [[T("Вперше"), firstTime(fault)], [T("Востаннє"), lastTime(fault)]];
  const told = times.filter((one): one is [string, InShort] => one[1] !== null);
  return (
    <div className="panel lvpick lvcode" id="lvpick">
      <div className="panelhead">
        <h3>{code}</h3>
        <button className="pickclose" type="button" aria-label={T("Прибрати код {code}", { code })} onClick={onPutAway}>
          ×
        </button>
      </div>
      <div className="lvsay">
        {fault === undefined ? null : <p className="lvbig">{fault.text}</p>}
        {fault === undefined || fault.causes.length > 0 || fault.means === null ? null : <p>{fault.means}</p>}
        {fault === undefined || fault.causes.length === 0 ? null : (
          <>
            <h4>{T("Можливі причини")}</h4>
            <CauseLines causes={fault.causes} />
          </>
        )}
        {told.length === 0 ? null : (
          <>
            <h4>{T("Коли виник")}</h4>
            <dl>
              {told.map(([label, { main, small }]) => (
                <Fragment key={label}>
                  <dt>{label}</dt>
                  <dd>
                    {main}
                    {small === null ? null : <small>{small}</small>}
                  </dd>
                </Fragment>
              ))}
            </dl>
          </>
        )}
      </div>
      <button className="secondary lvturn" type="button" onClick={onAdd}>
        {T("Додати інші параметри")}
      </button>
    </div>
  );
}

interface PickProps {
  readable: ModuleSurveyEntry[];
  /** The blocks' names, by block. */
  named: Record<string, string>;
  general: readonly ReadableIdentifierSummary[];
  set: string[];
  code: LiveState["code"];
  block: string;
  query: string;
  names: NameTables;
  lang: Language;
  onBlock: (block: string) => void;
  onQuery: (query: string) => void;
  onChoose: (key: string, on: boolean) => void;
  /** The way back to the code whose values are watched; without one the list stands by itself. */
  onBack: (() => void) | null;
}

/** SDD's general list behind the search; the first sixty found are shown. */
const SHOWN = 60;

/**
 * A block that answered, its parameters - the car's own first - and a search. One thing is offered
 * once: what the block has is not found again in the general list under the same words and unit,
 * and one the panel opened with from that list stands ticked in the block's own.
 */
const Pick = memo(function Pick({ readable, named, general, set, code, block, query, names, lang, onBlock, onQuery, onChoose, onBack }: PickProps) {
  const entry = readable.find((one) => one.ecuFamily === block) ?? readable[0];
  const fam = entry.ecuFamily;
  const all = useMemo(() => offersOf(fam, general), [fam, general]);
  const view = useMemo(() => {
    void lang;
    const nameOf = (offer: Offer) => parameterName(offer.name, offer.texts, names);
    const wordsOf = (offer: Offer) => `${nameOf(offer)}|${offer.unit ?? ""}`;
    const held = blockOffers(entry);
    const inBlock = new Set([...held.own, ...held.type].map((offer) => offer.key));
    const byKey = new Map(all.map((offer) => [offer.key, offer]));
    const read = new Map<string, Offer>();
    for (const key of set) {
      const offer = byKey.get(key);
      if (offer !== undefined && !inBlock.has(key)) read.set(wordsOf(offer), offer);
    }
    const once = new Set<string>();
    const mapped = (list: Offer[]) =>
      list
        .map((offer) => (set.includes(offer.key) ? offer : (read.get(wordsOf(offer)) ?? offer)))
        .filter((offer) => !once.has(offer.key) && Boolean(once.add(offer.key)));
    const own = mapped(held.own);
    const type = mapped(held.type);
    const mine = new Set([...own, ...type].map((offer) => offer.key));
    const same = new Set([...own, ...type].map(wordsOf));
    const rest = all.filter((offer) => !mine.has(offer.key) && !same.has(wordsOf(offer)));
    return { own, type, rest, nameOf };
  }, [entry, all, set, names, lang]);
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  const hit = (offer: Offer) => {
    const hay = `${view.nameOf(offer)} ${unitWord(offer.unit)}`.toLowerCase();
    return words.every((word) => hay.includes(word));
  };
  const a = view.own.filter(hit);
  const b = view.type.filter(hit);
  const g = words.length > 0 ? view.rest.filter(hit) : [];
  const shown = g.slice(0, SHOWN);
  const listed = new Map([...view.own, ...view.type, ...shown].map((offer) => [offer.key, offer]));
  const titles = titlesOf([...listed.keys()], false, (key) => {
    const offer = listed.get(key);
    return offer === undefined ? partsOf(key).name : view.nameOf(offer);
  });
  const fits = roomFor({ set, code });
  const option = (offer: Offer) => {
    const on = set.includes(offer.key);
    const off = !on && !fits(offer.key);
    const unit = unitWord(offer.unit);
    return (
      <label className={off ? "lvopt off" : "lvopt"} key={offer.key}>
        <input type="checkbox" className="lvbox" checked={on} disabled={off} onChange={(event) => onChoose(offer.key, event.target.checked)} />
        <span>{titles[offer.key]}</span>
        {unit === "" ? null : <small>{unit}</small>}
      </label>
    );
  };
  const group = (title: string, list: Offer[]) =>
    list.length === 0 ? null : (
      <>
        <div className="eyebrow lvgroup">{title}</div>
        {list.map(option)}
      </>
    );
  const total = view.rest.length;
  const generalLine =
    words.length > 0 ? (
      g.length === 0 ? null : (
        <>
          {group(T("Загальний список"), shown)}
          {g.length > SHOWN ? <div className="lvmore">{T("Ще {n} — уточніть пошук.", { n: whole(g.length - SHOWN) })}</div> : null}
        </>
      )
    ) : (
      <div className="lvmore">
        {T("Загальний список — ще {n} {w}, знайдіть пошуком.", {
          n: whole(total),
          w: counts(total, "параметр", "параметри", "параметрів"),
        })}
      </div>
    );
  return (
    <div className="panel lvpick" id="lvpick">
      <div className="panelhead">
        <h3>{T("Додати параметри")}</h3>
      </div>
      <label className="eyebrow lvlabel" htmlFor="lvblock">
        {T("Блок")}
      </label>
      <select id="lvblock" className="lvsel" value={fam} onChange={(event) => onBlock(event.target.value)}>
        {readable.map((one) => {
          const held = blockOffers(one);
          return (
            <option key={one.ecuFamily} value={one.ecuFamily}>
              {`${one.ecuFamily} — ${named[one.ecuFamily] ?? one.ecuFamily} · ${held.own.length + held.type.length}`}
            </option>
          );
        })}
      </select>
      <input
        id="lvq"
        className="pickq lvq"
        type="search"
        placeholder={T("Пошук параметра")}
        aria-label={T("Пошук параметра")}
        autoComplete="off"
        value={query}
        onChange={(event) => onQuery(event.target.value)}
      />
      <div className="lvlistwrap">
        <div className="lvlist" role="group" aria-label={T("Параметри блоку {id}", { id: fam })}>
          {a.length > 0 || b.length > 0 || g.length > 0 ? (
            <>
              {group(T("Для цього авто"), a)}
              {group(T("Для цього блоку"), b)}
              {generalLine}
            </>
          ) : words.length > 0 ? (
            <div className="picknone">{T("Нічого не знайдено.")}</div>
          ) : (
            generalLine
          )}
        </div>
      </div>
      <div className="lvcount">{code === null ? T("Вибрано {n} з {max}", { n: set.length, max: MOST }) : T("Можна додати ще {n}", { n: roomIn(set) })}</div>
      {onBack === null ? null : (
        <button className="secondary lvturn" type="button" onClick={onBack}>
          ← {T("Повернутися до коду")}
        </button>
      )}
    </div>
  );
});

// ------------------------------------------------------------------ the page

export function Live({ state, view, go, block, onBlock, query, onQuery, onChoose, onMark, onToggle, onPutAway }: LiveProps) {
  const { live, names, order, answers, lists } = state;
  const answered = useMemo(() => widened(order.filter((entry) => answers.get(entry.ecuFamily)?.state === "SUCCEEDED"), lists), [order, answers, lists]);
  const readable = useMemo(() => readableOf(answered), [answered]);
  const named = useMemo(() => Object.fromEntries(view.blocks.map((one) => [one.id, one.name])), [view]);
  // The data's own words for a parameter: it is called by them before its first reading is there.
  const texts = useMemo(() => {
    const offers = readable.map(blockOffers).flatMap(({ own, type }) => [...own, ...type]);
    return new Map(offers.map((offer) => [offer.key, offer.texts]));
  }, [readable]);
  // The code to whose values others are being added: the list stands in place of its card.
  const [adding, setAdding] = useState<LiveState["code"]>(null);
  const lang = language();
  if (readable.length === 0) {
    const silent = view.blocks.every((one) => one.state === "notread");
    const why =
      answered.length > 0
        ? T("Для блоків, що відповіли, поточних параметрів у даних немає.")
        : silent
          ? T("Блоки цього авто поки не читаємо.")
          : T("Жоден блок не відповів.");
    return (
      <>
        <Head page="live" go={go} />
        <div className="panel">
          <div className="empty">{why}</div>
        </div>
      </>
    );
  }
  if (live === null || live.car !== state.named?.car.key) {
    return (
      <>
        <Head page="live" go={go} />
        <div className="panel">
          <Empty>{T("Складаю перелік параметрів…")}</Empty>
        </div>
      </>
    );
  }

  const { code } = live;
  const nameOf: Namer = (key) => parameterName(partsOf(key).name, texts.get(key) ?? live.kept[key]?.value?.nameTexts ?? {}, names);
  const titles = titlesOf(live.set, true, nameOf);
  const values = code === null ? [] : valuesOf(lists, code);
  const states = new Set(values.filter((one) => !one.isMeasured).map((one) => one.key));
  const sections = sectionsOf(live.set, states, titlesOf(live.set, false, nameOf));
  const left = roomIn(live.set) > 0 ? 0 : values.filter((one) => !live.set.includes(one.key)).length;
  const dials = live.dial.speed !== null || live.dial.rpm !== null;
  // The engine's own block is known and gave no answer: the page says whose figures are not there.
  const mute = view.blocks.some((one) => ENGINE_BLOCKS.includes(one.id) && !ANSWERED.has(one.state));
  const shownTiles = live.tiles.filter((key) => live.set.includes(key));
  const mileage = mileageOf(view.blocks, state.mileage);
  const charted = live.chart.some((key) => live.set.includes(key));
  const beside = [block, code?.block, live.first].find((id) => readable.some((one) => one.ecuFamily === id)) ?? readable[0].ecuFamily;
  // From the code's card to the list of parameters, and back: the focus goes along.
  const turn = (to: LiveState["code"], focus: string) => {
    setAdding(to);
    requestAnimationFrame(() => document.querySelector<HTMLElement>(focus)?.focus());
  };
  return (
    <>
      <Head page="live" go={go} />
      {code === null ? null : (
        <div className="stats lvcodes">
          <Tiles live={live} titles={titles} />
        </div>
      )}
      <div className="split lvsplit">
        <div className="lvmain">
          {code !== null ? null : dials ? (
            <div className="cluster by-night" id="lvtiles">
              <Landscape />
              <Dial kind="speed" live={live} />
              <div className={shownTiles.length > 2 ? "cl-screen many" : "cl-screen"}>
                {shownTiles.length > 0 ? (
                  <Tiles live={live} titles={titles} />
                ) : (
                  <div className="empty cl-empty">{T("Позначте «Плитка» біля параметра в таблиці.")}</div>
                )}
                <div className="cl-odo">
                  <span className="eyebrow">{T("Пробіг")}</span>
                  {mileage.max === null ? <b className="muted">—</b> : <b>{`${whole(mileage.max)}\u00a0${unitText(mileage.unit)}`}</b>}
                </div>
              </div>
              <Dial kind="rpm" live={live} />
            </div>
          ) : (
            <div className="stats" id="lvtiles">
              <Tiles live={live} titles={titles} />
            </div>
          )}
          <div id="lvmain">
            {charted ? (
              <div className="panel">
                <div className="panelhead">
                  <h3>{T("Графік")}</h3>
                  <span className="muted lvwin">{T("останні 60 с")}</span>
                </div>
                <Chart live={live} titles={titles} />
              </div>
            ) : null}
            <div className="panel">
              <div className="panelhead">
                <h3>{code === null ? T("Параметри") : T("Параметри до коду {code}", { code: code.code })}</h3>
                <div className="lvstatus">
                  <Status live={live} onToggle={onToggle} />
                </div>
              </div>
              <Table live={live} sections={sections} mute={mute} onMark={onMark} onChoose={onChoose} />
              {left === 0 ? null : (
                <p className="muted gatenote">
                  {T("Разом читаються не всі: щоб додати ще {n} {w} до цього коду, приберіть зайві рядки.", {
                    n: left,
                    w: counts(left, "параметр", "параметри", "параметрів"),
                  })}
                </p>
              )}
            </div>
          </div>
        </div>
        {code !== null && adding !== code ? (
          <CodeCard
            code={code.code}
            fault={view.faults.find((one) => one.block === code.block && one.code === code.code)}
            onAdd={() => turn(code, "#lvq")}
            onPutAway={() => {
              onPutAway();
              turn(null, ".screen h2");
            }}
          />
        ) : (
          <Pick
            readable={readable}
            named={named}
            general={state.general ?? NONE}
            set={live.set}
            code={code}
            block={beside}
            query={query}
            names={names}
            lang={lang}
            onBlock={onBlock}
            onQuery={onQuery}
            onChoose={onChoose}
            onBack={code === null ? null : () => turn(null, ".lvturn")}
          />
        )}
      </div>
    </>
  );
}
