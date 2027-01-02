import { Fragment, type CSSProperties, type ReactNode } from "react";
import type { FuelTrimSnapshot } from "./contracts.generated";
import { isGoing } from "./course";
import { barsOf, factsOf, fieldsOf, heldOf, isTable, legendOf, orderOf, tilesOf, type Cell } from "./fuelTrimView";
import type { Go } from "./parts";
import type { SessionState } from "./session";
import { Facts, Mark, Quarter, Tiles } from "./Trial";
import type { View } from "./view";
import { T } from "./words";

export interface FuelTrimProps {
  state: SessionState;
  view: View;
  go: Go;
  /** The keys of the engine's checks: this is one of them. */
  keys: ReactNode;
  onBegin: () => void;
  onStop: () => void;
  onReport: (opener: HTMLElement) => void;
}

/**
 * «Паливна суміш» (ADR-0058, the owner's «Так, будуємо» of 2026-12-29): how much fuel the engine adds to what was reckoned for
 * it, or takes away, on SDD's limits. An engine that keeps it all in its memory is read at rest; the others are measured
 * while they run, at idle and then at speed, and the page leads the person through it.
 */
export function FuelTrim({ state, view, go, keys, onBegin, onStop, onReport }: FuelTrimProps) {
  const { fuelTrim, model, saveFailed } = state;
  const seen = fuelTrim === "failed" ? null : fuelTrim;
  const held = heldOf(state, view);
  const isOn = fuelTrim === null || isGoing(fuelTrim);
  const table = seen !== null && isTable(seen);
  return (
    <>
      <Tiles tiles={tilesOf(seen)} />
      <div className="split rtsplit spsplit">
        <div className="panel mfpanel ftpanel">
          <div className="panelhead">
            <h3>{T("Паливна суміш")}</h3>
            {keys}
          </div>
          <div className="enginesay">
            <p className="mfsay">{table ? T("Скільки палива двигун додає (+) чи забирає (−), %") : T("Скільки палива двигун додає чи забирає")}</p>
            {seen === null ? null : <Legend check={seen} />}
          </div>
          {seen === null || seen.rows.length === 0 ? (
            <div className="empty">{isOn ? T("Зчитую…") : T("Чисел не зчитано.")}</div>
          ) : (
            <>
              {table ? <Fields check={seen} /> : <Bars check={seen} />}
              <Facts facts={factsOf(seen, held)} />
            </>
          )}
        </div>
        <Quarter
          order={orderOf(fuelTrim, { held, isKept: model === null && !saveFailed, hasMisfire: state.misfireOffer === "READY" })}
          go={go}
          isGoing={isOn}
          isReady={state.connected && state.here}
          onBegin={onBegin}
          onStop={onStop}
          onReport={onReport}
        />
      </div>
    </>
  );
}

/** What the marks stand for: a shape for each, and its words. */
const Legend = ({ check }: { check: FuelTrimSnapshot }) => (
  <p className="mfsay ftlegend">
    {legendOf(check).map(({ mark, words }) => (
      <span key={words}>
        {mark === "ZONE" ? <i className="gbkey ftkey" aria-hidden="true" /> : mark === null ? null : <Mark mark={mark} words={null} />}
        {words}
      </span>
    ))}
  </p>
);

const percent = (place: number): string => `${place}%`;

// ------------------------------------------------------------------ side by side: a bar for each row of cylinders

function Bars({ check }: { check: FuelTrimSnapshot }) {
  const { head, columns, hasNow, zone, ticks } = barsOf(check);
  const rows = check.rows.length;
  const size = { "--n": columns.length, "--of": rows } as CSSProperties;
  /** The figures under the bars, a line of one kind; whose each is, is said to one who does not see where it stands. */
  const line = (kind: string, name: string, of: (cell: Cell, row: number) => { figure: string; tone: string; mark?: string | null }) => (
    <div className={`ftnums ${kind}`}>
      <span className="ftname">{name}</span>
      {columns.map((column) => (
        <div key={column.name}>
          {column.cells.map((cell, row) => {
            const { figure, tone, mark } = of(cell, row);
            return (
              <span className={tone || undefined} key={row}>
                <span className="sr">{`${rows > 1 ? `${T("Ряд {n}", { n: row + 1 })}, ` : ""}${column.name}: `}</span>
                {figure}
                {mark == null ? null : <span className="sr">{` ${mark}`}</span>}
              </span>
            );
          })}
        </div>
      ))}
    </div>
  );
  return (
    <div className="ftchart" style={size}>
      <div className="fthead">
        <span className="ftname">{head}</span>
        {columns.map((column) => (
          <div key={column.name}>
            <b>{column.name}</b>
            {column.note === null ? null : <small>{column.note}</small>}
          </div>
        ))}
      </div>
      <div className="ftplot" aria-hidden="true">
        <div className="ftaxis">
          <p className="up">
            <b>{T("↑ додає")}</b>
            <small>{T("суміш бідна")}</small>
          </p>
          <p className="down">
            <b>{T("↓ забирає")}</b>
            <small>{T("суміш багата")}</small>
          </p>
          {ticks.map(([at, words]) => (
            <i className={at <= 0 ? "first" : at >= 100 ? "last" : undefined} key={words} style={{ top: percent(at) }}>
              {words}
            </i>
          ))}
        </div>
        <div className="ftarea">
          <i className="band" style={{ top: percent(zone[0]), height: percent(zone[1] - zone[0]) }} />
          <i className="zero" />
          {columns.map((column) => (
            <div className="ftcol" key={column.name}>
              {column.cells.map((cell, row) => (
                <Bar cell={cell} key={row} />
              ))}
            </div>
          ))}
        </div>
      </div>
      {rows > 1 ? (
        <div className="ftnums rows" aria-hidden="true">
          <span className="ftname">{T("Ряд циліндрів")}</span>
          {columns.map((column) => (
            <div key={column.name}>
              {column.cells.map((_, row) => (
                <span key={row}>{row + 1}</span>
              ))}
            </div>
          ))}
        </div>
      ) : null}
      {line("big", T("Навчене, %"), ({ figure, tone, note }) => ({ figure, tone, mark: note }))}
      {hasNow ? line("small", T("Зараз, %"), ({ now }) => ({ figure: now.figure, tone: now.isOff ? "bad" : "" })) : null}
    </div>
  );
}

/** From nought up or down to the number; a mark where it is off, and in place of a bar where there is no number. */
function Bar({ cell }: { cell: Cell }) {
  const { bar, tone, mark } = cell;
  if (bar === null) {
    return (
      <div className="ftbar wait">
        <Mark mark={mark} words={null} />
      </div>
    );
  }
  return (
    <div className={`ftbar ${tone}`.trim()}>
      <i className={bar.isUp ? "fill up" : "fill down"} style={{ top: percent(bar.top), height: percent(bar.height) }} />
      {tone === "" ? null : (
        // At the scale's end the mark stands inside the bar, for there is nothing past it.
        <b className={bar.isUp ? "ftmark" : "ftmark under"} style={{ top: bar.isUp ? `max(30px, ${percent(bar.top)})` : `min(100% - 30px, ${percent(bar.top + bar.height)})` }}>
          <Mark mark={mark} words={null} />
        </b>
      )}
    </div>
  );
}

// ------------------------------------------------------------------ by the load and the speed: a table for each row of cylinders

function Fields({ check }: { check: FuelTrimSnapshot }) {
  const { rows, lines, speeds } = fieldsOf(check);
  const size = { "--n": speeds.length, "--r": lines.length } as CSSProperties;
  /** What stands in one line for every row of cylinders, a little apart. */
  const each = (of: (row: number) => ReactNode) =>
    rows.map((_, row) => (
      <Fragment key={row}>
        {row > 0 ? <i aria-hidden="true" /> : null}
        {of(row)}
      </Fragment>
    ));
  return (
    <div className={rows.length > 1 ? "fg" : "fg one"} style={size} role="table">
      <div role="row">
        <span className="ftname" role="columnheader">
          {T("Навантаження")}
        </span>
        {each((row) => (
          <div className="fghead" role="columnheader" aria-colspan={speeds.length}>
            <b>{rows[row].name}</b>
            {rows[row].note === null ? null : <small>{rows[row].note}</small>}
          </div>
        ))}
      </div>
      {lines.map(({ load, cells }) => (
        <div role="row" key={load}>
          <span className="fgload" role="rowheader">
            {load}
          </span>
          {each((row) => cells[row].map((cell, at) => <Field cell={cell} key={at} />))}
        </div>
      ))}
      <div role="row">
        <span className="ftname speeds" role="rowheader">
          {T("Оберти, об/хв")}
        </span>
        {each(() =>
          speeds.map((speed, at) => (
            <span className="fgspeed" role="cell" key={at}>
              {speed}
            </span>
          )),
        )}
      </div>
    </div>
  );
}

const Field = ({ cell: { tone, figure, note, mark } }: { cell: Cell }) => (
  <div className={`fgcell ${tone}`.trim()} role="cell">
    <b>{figure}</b>
    {note === null ? null : (
      <small>
        {tone === "bad" || tone === "warn" ? <Mark mark={mark} words={null} /> : null}
        {note}
      </small>
    )}
  </div>
);
