import { useMemo } from "react";
import { timesOf } from "./faultTimes";
import { FaultPill, Head, Stat, type Go } from "./parts";
import { endOfGearbox } from "./gearboxView";
import { endOfMisfire } from "./misfireView";
import { unitText } from "./sayings";
import type { SessionState } from "./session";
import {
  CMP,
  compareSessions,
  sessBlocks,
  sessionBefore,
  sessionsOf,
  sessResult,
  sessVolts,
  type CompareRow,
  type Sess,
} from "./sessionsView";
import { endOfTrial } from "./stopStartView";
import type { View } from "./view";
import { day, T, W, whole } from "./words";

export interface HistoryProps {
  state: SessionState;
  view: View;
  go: Go;
  /** The session whose details are open, and whether it stands beside the one before it. */
  chosen: string | null;
  onChoose: (key: string | null) => void;
  comparing: boolean;
  onCompare: (on: boolean) => void;
  onReport: (session: Sess, by: HTMLElement) => void;
  onPro: (by: HTMLElement) => void;
}

const NOTICE_KEPT = W("Сесії зберігаються на цьому комп’ютері.");
const NOTICE_MODEL = W("Сесії цифрової моделі не зберігаються.");

/** The date without its year, where the year stands beside it. */
const dayShort = (date: Date): string => day(date).replace(/ \d{4}$/, "");
const kmText = (km: number | null, unit: string): string => (km === null ? "—" : `${whole(km)}\u00a0${unitText(unit)}`);

function Tiles({ list, model }: { list: Sess[]; model: boolean }) {
  const [current, before] = list;
  let codesValue = "—";
  let codesWords = T("минулої сесії немає");
  let kmValue = "—";
  let kmWords = T("минулої сесії немає");
  if (before !== undefined) {
    const date = day(before.date);
    if (before.faults !== null) {
      const kinds = compareSessions(current, before).map((row) => row.kind);
      const n = (...of: string[]) => kinds.filter((kind) => of.includes(kind)).length;
      const a = n("fresh");
      const g = n("fixed", "gone", "wiped");
      const u = n("unheard", "unknown", "wipedUnread", "gatewayMaybe");
      codesValue = `+${a} / −${g}`;
      codesWords = u
        ? T("з’явилося {a} · зникло {g} · невідомо {u} від {date}", { a, g, u, date })
        : T("з’явилося {a} · зникло {g} від {date}", { a, g, date });
    } else codesWords = T("немає з чим порівняти");
    if (before.km !== null && current.km !== null) {
      // Kilometres are set against kilometres only, and the difference says its sign once (2026-12-22).
      if (before.kmUnit === "" || current.kmUnit === "") kmWords = T("одиниці пробігу не відомі: порівняти не можна");
      else if (before.kmUnit !== current.kmUnit) kmWords = T("в інших одиницях: порівняти не можна");
      else {
        const difference = current.km - before.km;
        kmValue =
          difference > 0
            ? `+${kmText(difference, current.kmUnit)}`
            : difference < 0
              ? `−${kmText(-difference, current.kmUnit)}`
              : kmText(0, current.kmUnit);
        kmWords = T("від {date}", { date });
      }
    } else kmWords = T("немає з чим порівняти");
  }
  return (
    <div className="stats">
      <Stat label="Сесій цього авто" value={list.length} words={[T(model ? "у цифровій моделі" : "на цьому комп’ютері")]} />
      <Stat label="Остання перевірка" value={day(current.date)} words={[T("ця сесія")]} tone="word" />
      <Stat label="Коди від минулої сесії" value={codesValue} words={[codesWords]} />
      <Stat label="Пробіг від минулої сесії" value={kmValue} words={[kmWords]} />
    </div>
  );
}

const Fact = ({ label, value }: { label: string; value: string }) => (
  <>
    <dt>{T(label)}</dt>
    <dd>{value}</dd>
  </>
);

/** The chosen session: what was done, the blocks, what came of it, and its report. */
function Details({ list, chosen, onChoose, onCompare, onReport }: { list: Sess[] } & Pick<HistoryProps, "chosen" | "onChoose" | "onCompare" | "onReport">) {
  const x = list.find((one) => one.key === chosen);
  if (x === undefined) {
    return (
      <>
        <div className="panelhead">
          <h3>{T("Обрана сесія")}</h3>
        </div>
        <div className="empty">{T("Оберіть сесію в переліку: «Деталі».")}</div>
      </>
    );
  }
  const trial = endOfTrial(x.stopStart);
  const misfires = endOfMisfire(x.misfire);
  const gearbox = endOfGearbox(x.gearbox);
  return (
    <>
      <div className="panelhead">
        <h3>{day(x.date)}</h3>
        <button className="pickclose" type="button" aria-label={T("Зняти вибір сесії")} onClick={() => onChoose(null)}>
          ×
        </button>
      </div>
      <dl className="bfacts">
        <Fact label="Дата" value={day(x.date)} />
        <Fact label="Що зроблено" value={x.did.join(", ") || "—"} />
        <Fact label="Блоки" value={sessBlocks(x)} />
        <Fact label="Результат" value={sessResult(x)} />
        <Fact label="Пробіг" value={kmText(x.km, x.kmUnit)} />
        <Fact label="АКБ" value={sessVolts(x)} />
        {trial === null ? null : <Fact label="Стоп-старт" value={trial} />}
        {misfires === null ? null : <Fact label="Пропуски запалювання" value={misfires} />}
        {gearbox === null ? null : <Fact label="Коробка передач" value={gearbox} />}
      </dl>
      {x.faults !== null && x.faults.length > 0 ? (
        <>
          <div className="eyebrow">{T("Коди")}</div>
          <ul className="sscodes">
            {x.faults.map((fault, at) => (
              <li key={`${fault.block} ${fault.code} ${at}`}>
                {`${fault.block} · ${fault.code} — ${fault.text}`}
                {timesOf(fault).map((time) => (
                  <small key={time}>{time}</small>
                ))}
              </li>
            ))}
          </ul>
        </>
      ) : null}
      <button className="primary" type="button" onClick={(event) => onReport(x, event.currentTarget)}>
        {T("Відкрити звіт")}
      </button>
      {sessionBefore(list, x) !== null ? (
        <button className="secondary" type="button" onClick={() => onCompare(true)}>
          {T("Порівняти з попередньою")}
        </button>
      ) : null}
    </>
  );
}

const Plate = ({ state }: { state: CompareRow["was"] }) => (state === null ? <span className="muted">—</span> : <FaultPill state={state} />);

/** Two sessions side by side: every code of either and what became of it. */
function Comparison({ x, y, rows, names }: { x: Sess; y: Sess; rows: CompareRow[]; names: Record<string, string> }) {
  const then = dayShort(y.date);
  const now = dayShort(x.date);
  return (
    <div className="panel">
      <div className="panelhead">
        <h3>{T("Що змінилося")}</h3>
      </div>
      {rows.length ? (
        <div className="tablewrap">
          <table className="data stack cmptable">
            <thead>
              <tr>
                <th>{T("Блок")}</th>
                <th>{T("Код")}</th>
                <th>{then}</th>
                <th>{now}</th>
                <th>{T("Що змінилося")}</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((row, at) => (
                <tr key={`${row.fault.block} ${row.fault.code} ${at}`}>
                  <td data-l={T("Блок")}>
                    {row.fault.block}
                    <small>{names[row.fault.block] ?? ""}</small>
                  </td>
                  <td data-l={T("Код")}>
                    <b>{row.fault.code}</b>
                    <small>{row.fault.text}</small>
                  </td>
                  <td data-l={then}>
                    <Plate state={row.was} />
                  </td>
                  <td data-l={now}>
                    <Plate state={row.now} />
                  </td>
                  <td data-l={T("Що змінилося")} className={CMP[row.kind][1] || undefined}>
                    {T(CMP[row.kind][0])}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      ) : (
        <div className="empty">{T("Кодів немає в жодній із двох сесій.")}</div>
      )}
    </div>
  );
}

function ComparisonSide({ x, y, rows, onBack }: { x: Sess; y: Sess; rows: CompareRow[]; onBack: () => void }) {
  const pair = (a: string, b: string) => (a === "—" && b === "—" ? "—" : `${a} → ${b}`);
  const n = (count: number | null) => (count === null ? "—" : String(count));
  const sums = (Object.keys(CMP) as Array<keyof typeof CMP>)
    .map((kind) => [kind, rows.filter((row) => row.kind === kind).length] as const)
    .filter(([, count]) => count > 0);
  return (
    <>
      <div className="panelhead">
        <h3>{T("Порівняння")}</h3>
        <button className="pickclose" type="button" aria-label={T("Повернутися до переліку сесій")} onClick={onBack}>
          ×
        </button>
      </div>
      <div className="bname">{`${dayShort(y.date)} → ${day(x.date)}`}</div>
      {sums.length ? (
        <ul className="cmpsum">
          {sums.map(([kind, count]) => (
            <li key={kind}>
              <span className={CMP[kind][1] || undefined}>{T(CMP[kind][0])}</span>
              <b>{count}</b>
            </li>
          ))}
        </ul>
      ) : null}
      <dl className="bfacts">
        <Fact label="Коди" value={pair(String(y.faults?.length ?? 0), String((x.found ?? x.faults ?? []).length))} />
        <Fact label="Блоків відповіло" value={pair(n(y.answered), n(x.answered))} />
        <Fact label="Блоків не відповіло" value={pair(n(y.silent), n(x.silent))} />
        <Fact label="Пробіг" value={pair(kmText(y.km, y.kmUnit), kmText(x.km, x.kmUnit))} />
        <Fact label="АКБ" value={pair(sessVoltsShort(y), sessVoltsShort(x))} />
      </dl>
    </>
  );
}

const sessVoltsShort = (x: Sess): string => sessVolts({ ...x, running: null });

export function History({ state, view, go, chosen, onChoose, comparing, onCompare, onReport, onPro }: HistoryProps) {
  const list = useMemo(() => sessionsOf(state, view), [state, view]);
  const model = state.model !== null;
  const unreadable = state.history?.unreadable ?? 0;
  // What could not be read is said, and not taken for sessions there are none of (2026-12-22).
  const notice = [
    T(model ? NOTICE_MODEL : NOTICE_KEPT),
    state.historyFailed ? T("Минулі сесії не вдалося прочитати з цього комп’ютера.") : "",
    unreadable > 0 ? T("Не вдалося прочитати файлів сесій: {n}.", { n: unreadable }) : "",
  ]
    .filter(Boolean)
    .join(" ");
  const names = Object.fromEntries(view.blocks.map((block) => [block.id, block.name]));
  const x = list.find((one) => one.key === chosen);
  const y = comparing && x !== undefined ? sessionBefore(list, x) : null;
  if (x !== undefined && y !== null) {
    const rows = compareSessions(x, y);
    const back = () => onCompare(false);
    return (
      <>
        <Head page="sessions" go={go} />
        <Tiles list={list} model={model} />
        <div className="split rtsplit">
          <Comparison x={x} y={y} rows={rows} names={names} />
          <div className="panel sspanel" aria-live="polite">
            <ComparisonSide x={x} y={y} rows={rows} onBack={back} />
          </div>
        </div>
      </>
    );
  }
  return (
    <>
      <Head page="sessions" go={go} />
      <Tiles list={list} model={model} />
      <div className="split rtsplit">
        <div className="panel">
          <div className="panelhead">
            <h3>{T("Сесії")}</h3>
            <div className="seg" role="group" aria-label={T("Чиї сесії")}>
              <button className="secondary" type="button" aria-pressed="true">
                {T("Це авто")}
              </button>
              <button className="secondary" type="button" aria-pressed="false" onClick={(event) => onPro(event.currentTarget)}>
                {T("Усі авто · PRO")}
              </button>
            </div>
          </div>
          <div className="tablewrap">
            <table className="data stack sstable">
              <thead>
                <tr>
                  <th>{T("Дата")}</th>
                  <th>{T("Що зроблено")}</th>
                  <th>{T("Результат")}</th>
                  <th>{T("Пробіг")}</th>
                  <th>
                    <span className="sr">{T("Деталі")}</span>
                  </th>
                </tr>
              </thead>
              <tbody>
                {list.map((one) => {
                  const on = chosen === one.key;
                  return (
                    <tr key={one.key} className={on ? "sel" : undefined}>
                      <td data-l={T("Дата")}>
                        {day(one.date)}
                        {one.current ? <span className="cur">{T("ця сесія")}</span> : null}
                      </td>
                      <td data-l={T("Що зроблено")}>{one.did.join(", ") || "—"}</td>
                      <td data-l={T("Результат")}>{sessResult(one)}</td>
                      <td className="num" data-l={T("Пробіг")}>
                        {kmText(one.km, one.kmUnit)}
                      </td>
                      <td data-l="">
                        <button className="secondary detbtn" type="button" aria-pressed={on} onClick={() => onChoose(on ? null : one.key)}>
                          {T("Деталі")}
                        </button>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
            <div className="notice in">{notice}</div>
          </div>
        </div>
        <div className="panel sspanel" aria-live="polite">
          <Details list={list} chosen={chosen} onChoose={onChoose} onCompare={onCompare} onReport={onReport} />
        </div>
      </div>
      <div className="notice">{notice}</div>
    </>
  );
}
