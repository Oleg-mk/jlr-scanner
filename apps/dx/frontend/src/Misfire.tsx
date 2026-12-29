import { useEffect, useLayoutEffect, useRef, useState, type CSSProperties, type ReactNode, type RefObject } from "react";
import type { CylinderReading, HeldFaultCode, MisfireSnapshot } from "./contracts.generated";
import { isGoing } from "./course";
import { averageOf, codeOf, countOf, heldOf, orderOf, shareOf, tilesOf } from "./misfireView";
import { Head, Stat, type Go } from "./parts";
import { wording } from "./proceduresView";
import { nameOfCode, type SessionState } from "./session";
import { Mark, Quarter } from "./Trial";
import { NONE } from "./trialView";
import type { View } from "./view";
import { language, T, whole } from "./words";

export interface MisfireProps {
  state: SessionState;
  view: View;
  go: Go;
  onBegin: () => void;
  onStop: () => void;
  /** Ask what may be wrong where a block keeps these codes. */
  onCauses: (codes: HeldFaultCode[]) => void;
}

/**
 * «Пропуски запалювання» (ADR-0056, the owner's «Так, будуй» of 2026-12-28): SDD's own check of which cylinder misfires. The
 * engine is seen from above, each cylinder where it stands in the car, with the counts its block keeps of it. An engine of before
 * 2010 says itself which it counts, and where nothing says how they stand they are listed by their numbers («Так, додаємо»,
 * 2026-12-29).
 */
export function Misfire({ state, view, go, onBegin, onStop, onCauses }: MisfireProps) {
  const { misfire, model, saveFailed, faultCauses } = state;
  const seen = misfire === "failed" ? null : misfire;
  const code = codeOf(state, view);
  const asked = JSON.stringify(code);
  useEffect(() => {
    const one = JSON.parse(asked) as HeldFaultCode | null;
    if (one !== null) onCauses([one]);
  }, [asked, onCauses]);
  const causes = code === null ? [] : (faultCauses.get(nameOfCode(code)) ?? []).map((one) => wording(one, language()));
  const order = orderOf(misfire, { held: heldOf(state, view), causes, isKept: model === null && !saveFailed });
  const isOn = misfire === null || isGoing(misfire);
  const isKnown = seen !== null && seen.cylinders.length > 0;
  const isListed = isKnown && seen.rows.length === 0;
  return (
    <>
      <Head page="misfire" go={go} />
      <div className="stats steady brief">
        {tilesOf(seen).map((tile) => (
          <Stat key={tile.title} label={tile.title} value={tile.figure} words={[tile.words]} />
        ))}
      </div>
      <div className="split rtsplit spsplit">
        <div className="panel mfpanel">
          <div className="panelhead">
            <h3>{!isKnown ? T("Циліндри") : isListed ? T("Циліндри за номерами") : T("Двигун згори")}</h3>
            {isKnown ? (
              <p className="mfsay">
                {isListed ? T("Де стоїть кожен циліндр, для цього двигуна невідомо.") : T("Велике число: від запуску двигуна. Мале: у середньому за десять запусків.")}
              </p>
            ) : null}
          </div>
          {!isKnown ? (
            <div className="empty">{isOn ? T("Зчитую…") : T("Лічильників не зчитано.")}</div>
          ) : isListed ? (
            <ByNumber cylinders={seen.cylinders} />
          ) : (
            <Above check={seen} />
          )}
        </div>
        <Quarter order={order} go={go} isGoing={isOn} isReady={state.connected && state.here} onBegin={onBegin} onStop={onStop} />
      </div>
    </>
  );
}

// ------------------------------------------------------------------ the engine from above

/** The least a plan of four rows needs, and what a row more takes. */
const LOW = 340;
const ROW = 66;
/** Under the bores: the cover of the chain, its pulley, and where the front of the car is. */
const FRONT = 70;
/** Beside two banks: the figures of each at their least width, and the gaps. The valley between the banks is to a row as `VALLEY`. */
const SIDES = 336;
const VALLEY = 0.74;
const between = (least: number, value: number, greatest: number): number => Math.max(least, Math.min(greatest, value));

interface Room {
  width: number;
  height: number;
}

/** The room the plan has, followed as the window changes: the engine is drawn as large as it allows, its figures always of one size. */
function useRoom(): [RefObject<HTMLDivElement | null>, Room] {
  const box = useRef<HTMLDivElement>(null);
  const [room, setRoom] = useState<Room>({ width: 0, height: 0 });
  useLayoutEffect(() => {
    const plan = box.current;
    if (plan === null) return;
    const measure = () => {
      const { width, height } = plan.getBoundingClientRect();
      setRoom((was) => (was.width === width && was.height === height ? was : { width, height }));
    };
    measure();
    // The tests' page has no layout, and nothing to follow.
    if (typeof ResizeObserver === "undefined") return;
    const follow = new ResizeObserver(measure);
    follow.observe(plan);
    return () => follow.disconnect();
  }, []);
  return [box, room];
}

function Above({ check }: { check: MisfireSnapshot }) {
  const [box, room] = useRoom();
  const known = new Map(check.cylinders.map((one) => [one.number, one]));
  const rows = check.rows.map((row) => row.flatMap((number) => known.get(number) ?? []));
  const isAcross = rows.length === 1;
  const byWidth = rows[0].length === 2 ? (room.width - SIDES) / (2 + VALLEY) : Infinity;
  const height = between(52, Math.floor(Math.min((room.height - FRONT - 4) / rows.length, byWidth)), 136);
  const width = between(104, Math.floor((room.width - 40) / rows[0].length), 230);
  const size = isAcross ? { "--col": `${width}px` } : { "--row": `${height}px`, minHeight: Math.max(LOW, rows.length * ROW + FRONT + 6) };
  return (
    <div className="mfplan" ref={box} style={size as CSSProperties}>
      {isAcross ? <Across bores={rows[0]} column={width} room={room} /> : <Along rows={rows} row={height} />}
    </div>
  );
}

/** One bank or two along the car, the figures of each beside it. */
function Along({ rows, row }: { rows: CylinderReading[][]; row: number }) {
  const banks = rows[0].length;
  const valley = Math.round(row * VALLEY);
  const width = banks * row + (banks - 1) * valley;
  const height = rows.length * row;
  const middle = (at: number) => at * row + row / 2;
  const lefts = banks === 2 ? [0, row + valley] : [0];
  // Under one narrow bank the words of the front are wider than it.
  const whole = Math.max(width, 164);
  return (
    <div className="mfvee">
      <Figures side="left" of={banks === 2 ? rows.map(([left]) => left) : []} />
      <svg className="mfengine" width={whole + 2} height={height + FRONT} viewBox={`${(width - whole) / 2 - 1} -1 ${whole + 2} ${height + FRONT}`} aria-hidden="true">
        {banks === 2 ? <Intake left={row} width={valley} row={row} rows={rows.length} /> : null}
        {lefts.map((left, bank) => (
          <g key={left}>
            <rect className="mfhead" x={left} y={0} width={row} height={height} rx={8} />
            {Array.from({ length: rows.length + 1 }, (_, at) =>
              [9, row - 9].map((x) => <circle className="mfbolt" key={`${at} ${x}`} cx={left + x} cy={between(9, at * row, height - 9)} r={2.5} />),
            )}
            {rows.map((each, at) => (
              <Bore key={each[bank].number} one={each[bank]} x={left + row / 2} y={middle(at)} r={Math.round(row * 0.37)} />
            ))}
          </g>
        ))}
        <path className="mfcover" d={`M10 ${height + 4}H${width - 10}l-14 16H24z`} />
        <circle className="mfpul" cx={width / 2} cy={height + 16} r={13} />
        <circle className="mfpul" cx={width / 2} cy={height + 16} r={4} />
        <Front x={width / 2} y={height + 42} />
      </svg>
      <Figures side="right" of={rows.map((each) => each[banks - 1])} />
    </div>
  );
}

/** What stands between two banks: the air's chamber, with a runner to each bore. */
function Intake({ left, width, row, rows }: { left: number; width: number; row: number; rows: number }) {
  return (
    <>
      <rect className="mfpipe" x={left + 12} y={Math.round(row * 0.22)} width={width - 24} height={Math.round(rows * row - row * 0.44)} rx={8} />
      {Array.from({ length: rows }, (_, at) => {
        const y = at * row + row / 2;
        return (
          <g key={at}>
            {[y - 7, y + 7].map((line) => (
              <path className="mfpipe" key={line} d={`M${left - 4} ${line}H${left + 12}M${left + width - 12} ${line}H${left + width + 4}`} />
            ))}
            <path className="mfpipe" d={`M${left + 22} ${y}H${left + width - 22}`} />
          </g>
        );
      })}
    </>
  );
}

/** One bank across the car, the figures over it. */
function Across({ bores, column, room }: { bores: CylinderReading[]; column: number; room: Room }) {
  const width = bores.length * column;
  const r = Math.round(Math.min(column * 0.3, between(24, (room.height - 200) * 0.36, 66)));
  const height = Math.round(r * 2.7);
  return (
    <div className="mfrow">
      <Figures side="up" of={bores} />
      <svg className="mfengine" width={width + 2} height={height + 40} viewBox={`-1 -1 ${width + 2} ${height + 40}`} aria-hidden="true">
        <rect className="mfhead" x={0} y={0} width={width} height={height} rx={8} />
        {Array.from({ length: bores.length + 1 }, (_, at) =>
          [9, height - 9].map((y) => <circle className="mfbolt" key={`${at} ${y}`} cx={between(9, at * column, width - 9)} cy={y} r={2.5} />),
        )}
        {bores.map((one, at) => (
          <Bore key={one.number} one={one} x={at * column + column / 2} y={height / 2} r={r} />
        ))}
        <Front x={width / 2} y={height + 16} />
      </svg>
    </div>
  );
}

const TONE: Record<CylinderReading["mark"], string> = { GOOD: "", BAD: " bad", WAITING: " wait", SILENT: " wait" };
const markWords = ({ mark }: CylinderReading): string | null => (mark === "BAD" ? T("пропускає") : mark === "GOOD" ? T("не пропускає") : null);

function Bore({ one, x, y, r }: { one: CylinderReading; x: number; y: number; r: number }) {
  return (
    <g className={`mfbore${TONE[one.mark]}`}>
      <circle cx={x} cy={y} r={r} />
      <circle className="in" cx={x} cy={y} r={r - 6} />
      <text x={x} y={y + 7} textAnchor="middle">
        {one.number}
      </text>
    </g>
  );
}

const Front = ({ x, y }: { x: number; y: number }) => (
  <g className="mffront">
    <path d={`M${x - 74} ${y + 5}l8 7 8-7M${x + 58} ${y + 5}l8 7 8-7`} />
    <text x={x} y={y + 13} textAnchor="middle">
      {T("перед авто")}
    </text>
  </g>
);

/** The figures of the cylinders of one side, each beside its bore. */
function Figures({ side, of }: { side: "left" | "right" | "up"; of: CylinderReading[] }): ReactNode {
  return (
    <ul className={side === "up" ? "mfside up" : "mfside"}>
      {of.map((one) => (
        <li className={`mffig ${side}${TONE[one.mark]}`} key={one.number}>
          <div>
            <strong>
              <span className="sr">{`${T("Циліндр {n}", { n: one.number })}: `}</span>
              {countOf(one)}
            </strong>
            <small>{averageOf(one)}</small>
          </div>
          <Mark mark={one.mark} words={markWords(one)} />
        </li>
      ))}
    </ul>
  );
}

// ------------------------------------------------------------------ the cylinders by their numbers alone

/** A row for each, as the gearbox has for its clutches: nothing in it may be taken for a bank of the engine. */
function ByNumber({ cylinders }: { cylinders: readonly CylinderReading[] }) {
  const sides = [
    { of: "count", name: T("Від запуску двигуна") },
    { of: "average", name: T("У середньому за десять запусків") },
  ] as const;
  return (
    <div className="gbtable mflist">
      <div className="gbrow gbhead">
        <span />
        {sides.map(({ of, name }) => (
          <div className="gbcell" key={of}>
            <b>{name}</b>
          </div>
        ))}
        <span />
      </div>
      <ul className="gbrows">
        {cylinders.map((one) => (
          <li className="gbrow" key={one.number}>
            <svg className="mfone" viewBox="0 0 48 48" aria-hidden="true">
              <Bore one={one} x={24} y={24} r={22} />
            </svg>
            <span className="sr">{T("Циліндр {n}", { n: one.number })}</span>
            {sides.map(({ of, name }) => {
              const times = one[of];
              return (
                <div className={one.mark === "BAD" && times !== null && times > 0 ? "gbcell bad" : "gbcell"} key={of}>
                  <div className="gbbar" aria-hidden="true">
                    <i className="fill" style={{ left: 0, width: `${shareOf(of, one, cylinders)}%` }} />
                  </div>
                  <div className="gbnum">
                    <span className="sr">{`${name}: `}</span>
                    <strong>{times === null ? NONE : whole(times)}</strong>
                    {one.mark === "SILENT" ? <small>{T("блок не рахує")}</small> : null}
                  </div>
                </div>
              );
            })}
            <Mark mark={one.mark} words={markWords(one)} />
          </li>
        ))}
      </ul>
    </div>
  );
}
