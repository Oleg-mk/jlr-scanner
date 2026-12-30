import type { GearboxSnapshot } from "./contracts.generated";
import { isGoing } from "./course";
import { Gears } from "./Gears";
import { axesOf, factsOf, orderOf, rowsOf, tilesOf, type Axis, type Cell, type Row } from "./gearboxView";
import { orderOfGears, tilesOfGears } from "./gearsView";
import { Head, type Go } from "./parts";
import type { SessionState } from "./session";
import { Facts, Mark, Quarter, Tiles } from "./Trial";
import { NONE, type MarkId } from "./trialView";
import { T, W } from "./words";

/** What the page shows: what the clutches have learned, or, where the gearbox has that check too, whether its gears engage. */
export type GearboxPart = "clutches" | "gears";
const PARTS: ReadonlyArray<readonly [part: GearboxPart, name: string]> = [
  ["clutches", W("Фрикціони")],
  ["gears", W("Передачі")],
];

export interface GearboxProps {
  state: SessionState;
  go: Go;
  part: GearboxPart;
  onPart: (part: GearboxPart) => void;
  /** From the clutches on to the gears, by the page's own key. */
  onGears: () => void;
  onBegin: () => void;
  onStop: () => void;
  onReport: (opener: HTMLElement) => void;
}

/**
 * «Коробка передач» (ADR-0057, the owner's «Так, будуємо» of 2026-12-28): how far the gearbox's own block has had to correct
 * each of its clutches, on SDD's scales with SDD's limits. Where a clutch has still to learn the page leads the drive that
 * teaches it: what to do now stands in one box, and nothing else on the page moves. An older gearbox is checked for the wear of
 * one of them («Так, будуємо», 2026-12-29), and beside its one scale stands when each takes hold. SDD checks the nine-speed's
 * gears as well («Так, будуємо», 2026-12-30): that is the page's other view, and each view makes its own check while it is open.
 */
export function Gearbox({ state, go, part, onPart, onGears, onBegin, onStop, onReport }: GearboxProps) {
  const { gearbox, gears, gearsOffer, model, saveFailed } = state;
  const hasGears = gearsOffer === true;
  const isGears = hasGears && part === "gears";
  const isOn = isGears ? gears === null || isGoing(gears) : gearbox === null || isGoing(gearbox);
  const seen = gearbox === "failed" ? null : gearbox;
  const driven = gears === "failed" ? null : gears;
  const isKept = model === null && !saveFailed;
  return (
    <>
      <Head page="gearbox" go={go} />
      <Tiles tiles={isGears ? tilesOfGears(driven) : tilesOf(seen)} />
      <div className="split rtsplit spsplit">
        <div className="panel mfpanel gbpanel">
          <div className="panelhead">
            <h3>{isGears ? T("Передачі коробки") : T("Фрикціони коробки")}</h3>
            {isGears ? null : (
              <p className="mfsay">
                <span className="gbkey" aria-hidden="true" />
                {T("норма")}
                <span className="gbsay">{T("0 — без поправки. Що далі від нуля, то більше блок коробки підлаштувався.")}</span>
              </p>
            )}
            {hasGears ? (
              <div className="seg gkseg" role="group" aria-label={T("Що перевірити в коробці")}>
                {PARTS.map(([id, name]) => (
                  <button className="secondary" type="button" aria-pressed={part === id} onClick={() => onPart(id)} key={id}>
                    {T(name)}
                  </button>
                ))}
              </div>
            ) : null}
          </div>
          {isGears && driven !== null && driven.gears.length > 0 ? (
            <Gears seen={driven} />
          ) : !isGears && seen !== null && seen.clutches.length > 0 ? (
            <Clutches check={seen} />
          ) : (
            <div className="empty">{isOn ? T("Зчитую…") : T("Чисел не зчитано.")}</div>
          )}
        </div>
        <Quarter
          order={isGears ? orderOfGears(gears, isKept) : orderOf(gearbox, isKept, hasGears)}
          go={go}
          isGoing={isOn}
          isReady={state.connected && state.here}
          onBegin={onBegin}
          onStart={onGears}
          onStop={onStop}
          onReport={onReport}
        />
      </div>
    </>
  );
}

const MARK_WORDS: Record<MarkId | "LEARNED", string | null> = {
  GOOD: W("у нормі"),
  LEARNED: W("вже навчився"),
  BAD: W("за межею"),
  LEARNING: W("ще вчиться"),
  WARN: null,
  NEXT: null,
  WAITING: null,
  SILENT: null,
};
/** What the mark says to one who does not see it. */
const markWords = (mark: MarkId | "LEARNED"): string | null => {
  const words = MARK_WORDS[mark];
  return words === null ? null : T(words);
};

function Clutches({ check }: { check: GearboxSnapshot }) {
  const axes = axesOf(check);
  const rows = rowsOf(check);
  const isOlder = check.wear !== null;
  return (
    <>
      <div className={isOlder ? "gbtable gbone" : "gbtable"}>
        <div className="gbrow gbhead">
          <span />
          {axes.map((axis) => (
            <Heading axis={axis} key={axis.name} />
          ))}
          {isOlder ? (
            <div className="gbcell gbwhenhead">
              <b>{T("Коли вмикається")}</b>
            </div>
          ) : null}
          <span />
        </div>
        <ul className="gbrows">
          {rows.map((row) => (
            <Clutch row={row} axes={axes} isOlder={isOlder} key={row.name} />
          ))}
        </ul>
      </div>
      <Facts facts={factsOf(check)} />
    </>
  );
}

const percent = (place: number): string => `${place}%`;

/** A measure's name, and under it what its scale runs through. */
function Heading({ axis }: { axis: Axis }) {
  return (
    <div className="gbcell">
      <b>{axis.name}</b>
      <div className="gbticks" aria-hidden="true">
        {axis.ticks.map(([at, words]) => (
          <i className={at <= 0 ? "first" : at >= 100 ? "last" : undefined} key={words} style={{ left: percent(at) }}>
            {words}
          </i>
        ))}
      </div>
      <small>{axis.note}</small>
    </div>
  );
}

function Clutch({ row, axes, isOlder }: { row: Row; axes: readonly Axis[]; isOlder: boolean }) {
  const tone = row.mark === "BAD" ? " bad" : row.mark === "LEARNING" ? " young" : "";
  return (
    <li className={`gbrow${tone}`}>
      <Disc name={row.name} tone={tone} />
      <span className="sr">{T("Фрикціон {x}", { x: row.name })}</span>
      {row.cells.map((cell, at) => (
        <Scale cell={cell} axis={axes[at]} key={axes[at].name} />
      ))}
      {isOlder ? <div className="gbwhen">{row.engages ?? NONE}</div> : null}
      {row.mark === null ? <span /> : <Mark mark={row.mark === "LEARNED" ? "GOOD" : row.mark} words={markWords(row.mark)} />}
    </li>
  );
}

/** A clutch's plate from its side: the teeth it is held by, and its letter. */
const Disc = ({ name, tone }: { name: string; tone: string }) => (
  <svg className={`gbdisc${tone}`} viewBox="0 0 48 48" aria-hidden="true">
    <circle cx="24" cy="24" r="21.4" />
    <g>
      {Array.from({ length: 24 }, (_, at) => (
        <path d="M24 2.6v5" transform={`rotate(${at * 15} 24 24)`} key={at} />
      ))}
    </g>
    <circle className="in" cx="24" cy="24" r="16.4" />
    <text x="24" y="30" textAnchor="middle">
      {name}
    </text>
  </svg>
);

/** One correction: how far from nought it is, against what is allowed, and how many times it was learned. */
function Scale({ cell, axis }: { cell: Cell; axis: Axis }) {
  const [from, to] = axis.zone;
  return (
    <div className={`gbcell ${cell.tone}`.trim()}>
      <div className="gbbar" aria-hidden="true">
        {axis.hasLimits && cell.isJudged ? <i className="zone" style={{ left: percent(from), right: percent(100 - to) }} /> : null}
        {cell.at === null ? null : <i className="fill" style={{ left: percent(Math.min(axis.zero, cell.at)), width: percent(Math.abs(cell.at - axis.zero)) }} />}
        <i className="zero" style={{ left: percent(axis.zero) }} />
        {cell.at === null ? null : <i className="at" style={{ left: percent(cell.at) }} />}
      </div>
      <div className="gbnum">
        <span className="sr">{`${axis.name}: `}</span>
        <strong>{cell.figure}</strong>
        <small>{cell.note}</small>
      </div>
    </div>
  );
}
