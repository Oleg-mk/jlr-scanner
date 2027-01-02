import { Fragment, useMemo, type ReactNode } from "react";
import { CauseLines } from "./CauseLines";
import { isOfChain } from "./chainView";
import { areAtOdds, countersOf, eventsOf, firstTime, isTold, lastTime, momentsOf, type InShort } from "./faultTimes";
import { parameterName, titlesOf, unitWord, valuesOf, type CodeValue, type NameTables } from "./liveView";
import { isMisfire } from "./misfireView";
import { nameOfPlace, type EngineCheck } from "./pages";
import { Empty, FaultPill, Head, type Go } from "./parts";
import { noCodes } from "./sayings";
import { readOver, type SessionState } from "./session";
import { isExplained, keyOfFault, type Block, type Fault, type View } from "./view";
import { codes, inBlocks, T, W } from "./words";

/** What the codes are gathered by: the blocks that hold them, or the kilometres they came at. */
export type FaultsBy = "blocks" | "distance";

export interface FaultsProps {
  state: SessionState;
  view: View;
  go: Go;
  /** The blocks ticked; none means all that can be cleared. */
  ticked: ReadonlySet<string>;
  onTick: (block: string, on: boolean) => void;
  /** The code whose words are open: "PCM|P0171-00". */
  open: string | null;
  onOpen: (key: string | null) => void;
  by: FaultsBy;
  onBy: (by: FaultsBy) => void;
  onClear: (opener: HTMLElement, blocks: string[], chosen: boolean) => void;
  /** Read these blocks' codes again over the link in hand (2026-12-22). */
  onRefresh: (blocks: string[]) => void;
  /** The live values that go with the code (ADR-0061). */
  onLive: (fault: Fault) => void;
}

interface Group {
  block: Block;
  faults: Fault[];
}

/** The codes by block, the most pressing first: a block erases all its codes at once, so a block is what is ticked. */
function grouped(view: View): Group[] {
  const groups: Group[] = [];
  for (const fault of view.faults) {
    const there = groups.find((group) => group.block.id === fault.block);
    const block = view.blocks.find((one) => one.id === fault.block);
    if (there) there.faults.push(fault);
    else if (block) groups.push({ block, faults: [fault] });
  }
  return groups;
}

/** What has to be read again before it can be cleared, why, and the key that reads it. */
function ReadAgain({ state, stale, onRefresh }: { stale: string[] } & Pick<FaultsProps, "state" | "onRefresh">) {
  const unsure = [...state.unsure];
  if (stale.length === 0 && unsure.length === 0) return null;
  return (
    <>
      {stale.length > 0 ? (
        <p className="muted gatenote">{T("Кабель під’єднали до авто знову після читання: щоб стерти коди, прочитайте їх знову.")}</p>
      ) : null}
      {unsure.length > 0 ? (
        <p className="muted gatenote">
          {T("Після стирання чи процедури не прочитано знову: {list}. Що там зараз, невідомо: прочитайте коди знову.", { list: unsure.join(", ") })}
        </p>
      ) : null}
      <button
        className="clearall"
        type="button"
        disabled={state.refreshing !== null}
        onClick={() => onRefresh([...new Set([...stale, ...unsure])])}
      >
        {T("Прочитати коди знову")}
      </button>
    </>
  );
}

export function Faults({ state, view, go, ticked, onTick, open, onOpen, by, onBy, onClear, onRefresh, onLive }: FaultsProps) {
  const groups = grouped(view);
  const { lists } = state;
  const looks = useMemo(() => new Map(view.faults.map((fault) => [fault, valuesOf(lists, fault)] as const)), [view, lists]);
  const able = state.stage === 3 && state.connected && state.here;
  if (groups.length === 0) {
    return (
      <>
        <Head page="faults" go={go} />
        <div className="panel">
          <div className="panelhead">
            <h3>{T("Коди несправностей")}</h3>
          </div>
          <Empty>{noCodes(view, state)}</Empty>
          {able ? <ReadAgain state={state} stale={[]} onRefresh={onRefresh} /> : null}
        </div>
      </>
    );
  }
  // A code read through a gateway is cleared by nothing here: its block has no way of its own for the clear.
  const clearable = groups.filter((group) => !group.block.viaGateway).map((group) => group.block.id);
  const chosen = clearable.filter((id) => ticked.has(id));
  // A clear is confirmed on codes read over the link the core holds: read over another, they are read again first (2026-12-22).
  const stale = clearable.filter((id) => !readOver(state, id));
  // And on codes read since the last clear or procedure of their block (2026-12-25).
  const known = stale.length === 0 && !clearable.some((id) => state.unsure.has(id));
  // Only what the blocks wrote down is shown: a car that keeps nothing with its codes has neither the columns nor the choice.
  const events = view.faults.some((fault) => (fault.kept?.event ?? null) !== null);
  const firsts = events || view.faults.some((fault) => firstTime(fault) !== null);
  const lasts = view.faults.some((fault) => lastTime(fault) !== null);
  const byDistance = events && by === "distance";
  const blockCell = (id: string, rows?: number) => (
    <BlockCell
      key="block"
      id={id}
      name={view.blocks.find((block) => block.id === id)?.name}
      rows={rows}
      ticked={ticked.has(id)}
      onTick={able && clearable.includes(id) ? onTick : null}
    />
  );
  const firstCell = (told: InShort | null, rows?: number) => <TimeCell key="first" label={T("Вперше")} told={told} rows={rows} />;
  /** The engine's check made for such a code, where this engine has it (ADR-0056, ADR-0067). */
  const checkOf = (fault: Fault): EngineCheck | null =>
    isMisfire(state, fault) && !go.lacks("misfire") ? "misfire" : isOfChain(state, fault) && !go.lacks("chain") ? "chain" : null;
  const rest = { view, open, onOpen, ticked, names: state.names, lasts, looks, onLive, checkOf, onCheck: go };
  return (
    <>
      <Head page="faults" go={go} />
      <div className="panel">
        <div className="panelhead">
          <h3>{T("{codes} у {n} {where}", { codes: codes(view.faults.length), n: groups.length, where: inBlocks(groups.length) })}</h3>
          {events ? (
            <div className="seg" role="group" aria-label={T("Як зібрати коди")}>
              <button className="secondary" type="button" aria-pressed={!byDistance} onClick={() => onBy("blocks")}>
                {T("За блоками")}
              </button>
              <button className="secondary" type="button" aria-pressed={byDistance} onClick={() => onBy("distance")}>
                {T("За пробігом")}
              </button>
            </div>
          ) : null}
        </div>
        <div className="tablewrap">
          <table className="data stack faulttable">
            <thead>
              <tr>
                {byDistance ? <th className="by">{T("Вперше")}</th> : null}
                <th className="by">{T("Блок")}</th>
                {firsts && !byDistance ? <th className="by">{T("Вперше")}</th> : null}
                <th className="num">{T("Код")}</th>
                <th>{T("Опис")}</th>
                {lasts ? <th className="by">{T("Востаннє")}</th> : null}
                <th className="st">{T("Стан")}</th>
              </tr>
            </thead>
            <tbody>
              {byDistance
                ? eventsOf(view.faults).map(({ key, first, faults }) => (
                    <CodeRows
                      key={key}
                      faults={faults}
                      over={(rows) => firstCell(first ?? { main: T("Пробіг не записано"), small: null }, rows)}
                      beside={(fault) => blockCell(fault.block)}
                      {...rest}
                    />
                  ))
                : groups.map(({ block, faults }) => (
                    <CodeRows
                      key={block.id}
                      faults={faults}
                      over={(rows) => blockCell(block.id, rows)}
                      beside={firsts ? (fault) => firstCell(firstTime(fault)) : null}
                      {...rest}
                    />
                  ))}
            </tbody>
          </table>
        </div>
        {groups.some((group) => group.block.viaGateway) ? (
          <p className="muted gatenote">{T("Коди блоків за шлюзом тут не стираються: стирання через шлюз поки немає.")}</p>
        ) : null}
        {groups.some((group) => group.block.mayBeGateway) ? (
          <p className="muted gatenote">
            {T("Коди {list} могли прийти від самого шлюзу: номер деталі блока не вдалося відрізнити від шлюзового.", {
              list: groups
                .filter((group) => group.block.mayBeGateway)
                .map((group) => group.block.id)
                .join(", "),
            })}
          </p>
        ) : null}
        {able ? <ReadAgain state={state} stale={stale} onRefresh={onRefresh} /> : null}
        {able && known && clearable.length > 0 ? (
          <button
            className="clearall"
            type="button"
            onClick={(event) => onClear(event.currentTarget, chosen.length ? chosen : clearable, chosen.length > 0)}
          >
            {chosen.length
              ? T("Стерти коди у вибраних блоках ({n})", { n: chosen.length })
              : T("Стерти коди в {n} {where}", { n: clearable.length, where: inBlocks(clearable.length) })}
          </button>
        ) : null}
      </div>
    </>
  );
}

/** The first time of a code or the last, or that its block wrote none down; over several rows it stays while they pass. */
function TimeCell({ label, told, rows }: { label: string; told: InShort | null; rows?: number }) {
  const words = (
    <>
      {told?.main ?? "—"}
      {told === null || told.small === null ? null : <small>{told.small}</small>}
    </>
  );
  return (
    <td className="when" rowSpan={rows} data-l={label}>
      {rows === undefined ? words : <div className="stays">{words}</div>}
    </td>
  );
}

/**
 * The block of a code, with the tick that chooses it for the clear: the block erases all its codes at once, so the tick
 * is the block's own wherever it stands. Its place is kept where there is nothing to tick, and over several rows the
 * name stays while they pass.
 */
function BlockCell({
  id,
  name,
  rows,
  ticked,
  onTick,
}: { id: string; name?: string; rows?: number; ticked: boolean; onTick: FaultsProps["onTick"] | null }) {
  const words = (
    <span>
      {id}
      <small>{name}</small>
    </span>
  );
  const look = rows === undefined ? "blockpick" : "blockpick stays";
  return (
    <td rowSpan={rows} data-l={T("Блок")}>
      {onTick === null ? (
        <div className={look}>{words}</div>
      ) : (
        <label className={look}>
          <input
            type="checkbox"
            className="pickblock"
            checked={ticked}
            aria-label={T("Вибрати блок {id}", { id })}
            onChange={(event) => onTick(id, event.target.checked)}
          />
          {words}
        </label>
      )}
    </td>
  );
}

interface CodeRowsProps extends Pick<FaultsProps, "open" | "onOpen" | "ticked" | "onLive"> {
  view: View;
  faults: readonly Fault[];
  /** What the codes are gathered by: one cell over all of their rows. */
  over: (rows: number) => ReactNode;
  /** The other of the two they may be gathered by, beside each code; none where nothing is known of it. */
  beside: ((fault: Fault) => ReactNode) | null;
  /** Whether any code of the car says when it was there last. */
  lasts: boolean;
  names: NameTables;
  /** What there is to look at live for each code. */
  looks: ReadonlyMap<Fault, readonly CodeValue[]>;
  /** The engine's own check that says more of what this code speaks of, where there is one; the key to it. */
  checkOf: (fault: Fault) => EngineCheck | null;
  onCheck: (check: EngineCheck) => void;
}

/** The codes gathered by one block or by one distance, each with its words under it when it is open. */
function CodeRows({ view, faults, over, beside, open, onOpen, ticked, lasts, names, looks, onLive, checkOf, onCheck }: CodeRowsProps) {
  const rows = faults.map((fault) => {
    const key = keyOfFault(fault, view.faults);
    const values = looks.get(fault) ?? [];
    const check = checkOf(fault);
    const leads = check !== null || values.length > 0;
    const told = isExplained(fault) || leads;
    return { fault, key, values, check, leads, told, isOpen: told && open === key };
  });
  const height = rows.length + rows.filter(({ isOpen }) => isOpen).length;
  const columns = 3 + Number(beside !== null) + Number(lasts);
  return rows.map(({ fault, key, values, check, leads, told, isOpen }, at) => {
    const on = ticked.has(fault.block);
    return (
      <Fragment key={key}>
        <tr className={[on ? "sel" : "", isOpen ? "open" : ""].filter(Boolean).join(" ")}>
          {at === 0 ? over(height) : null}
          {beside?.(fault)}
          <td className="num" data-l={T("Код")}>
            {fault.code}
          </td>
          <td data-l={T("Опис")}>
            {told ? (
              <button className="rowbtn" type="button" aria-expanded={isOpen} onClick={() => onOpen(isOpen ? null : key)}>
                {fault.text} <span className="muted">{isOpen ? "▴" : "▾"}</span>
              </button>
            ) : (
              fault.text
            )}
          </td>
          {lasts ? <TimeCell label={T("Востаннє")} told={lastTime(fault)} /> : null}
          <td data-l={T("Стан")}>
            <FaultPill state={fault.state} />
          </td>
        </tr>
        {isOpen ? (
          <tr className={on ? "explain sel" : "explain"}>
            <td colSpan={columns} data-l="">
              {!leads ? (
                <Told fault={fault} names={names} />
              ) : (
                <div className="lvof">
                  {isExplained(fault) ? (
                    <div>
                      <Told fault={fault} names={names} />
                    </div>
                  ) : null}
                  <aside className="lvlook">
                    {check === null ? null : <Checked check={check} onCheck={onCheck} />}
                    {values.length > 0 ? <Looked values={values} names={names} onLive={() => onLive(fault)} /> : null}
                  </aside>
                </div>
              )}
            </td>
          </tr>
        ) : null}
      </Fragment>
    );
  });
}

/** The words of an opened code. */
function Told({ fault, names }: { fault: Fault; names: NameTables }) {
  return (
    <>
      {fault.means !== null ? (
        <>
          <h4>{T("Що це означає")}</h4>
          <p>{fault.means}</p>
        </>
      ) : null}
      {fault.causes.length > 0 ? (
        <>
          <h4>{T("Можливі причини")}</h4>
          <CauseLines causes={fault.causes} />
        </>
      ) : null}
      {fault.todo !== null ? (
        <>
          <h4>{T("Що робити")}</h4>
          <p>{fault.todo}</p>
        </>
      ) : null}
      <When fault={fault} names={names} />
    </>
  );
}

/** What a check says of the thing its codes only point to. */
const SHOWS: Partial<Record<EngineCheck, string>> = {
  misfire: W("Покаже, який циліндр пропускає і скільки разів."),
  chain: W("Покаже, на скільки градусів розтягнувся ланцюг і чи час його міняти."),
};

/** The check made for such a code: it stands first, for it measures what the code only speaks of. */
function Checked({ check, onCheck }: { check: EngineCheck; onCheck: (check: EngineCheck) => void }) {
  return (
    <div>
      <h4>{T("Перевірка до коду")}</h4>
      <button className="secondary" type="button" onClick={() => onCheck(check)}>
        {nameOfPlace(check)}
      </button>
      <p>{T(SHOWS[check] ?? "")}</p>
    </div>
  );
}

/** So many of a code's live values are named in its box. */
const NAMED = 6;

/** What there is to look at live for the code, and the key that leads to it. */
function Looked({ values, names, onLive }: { values: readonly CodeValue[]; names: NameTables; onLive: () => void }) {
  // The line that says how many are left takes a place of its own.
  const shown = values.length > NAMED ? values.slice(0, NAMED - 1) : values;
  const offers = new Map(shown.map((one) => [one.key, one]));
  const titles = titlesOf([...offers.keys()], true, (key) => {
    const { name, texts } = offers.get(key) as CodeValue;
    return parameterName(name, texts, names);
  });
  return (
    <div>
      <h4>{T("Поточні дані до коду")}</h4>
      <button className="secondary" type="button" onClick={onLive}>
        {T("Дивитися наживо")}
      </button>
      <ul>
        {shown.map(({ key, unit }) => (
          <li key={key}>
            <span>{titles[key]}</span>
            {unitWord(unit) === "" ? null : <small>{unitWord(unit)}</small>}
          </li>
        ))}
        {values.length > shown.length ? <li className="more">{T("і ще {n}", { n: values.length - shown.length })}</li> : null}
      </ul>
    </div>
  );
}

/** What the block wrote down with the code: the first time and the last side by side, then what it counted. */
function When({ fault, names }: { fault: Fault; names: NameTables }) {
  if (!isTold(fault.kept)) return null;
  const { columns, rows } = momentsOf(fault.kept, names);
  const counters = countersOf(fault.kept.counters);
  return (
    <>
      <h4>{T("Коли виник")}</h4>
      <table className="whens">
        {rows.length > 0 ? (
          <>
            <thead>
              <tr>
                <td />
                {columns.map((label) => (
                  <th key={label} scope="col">
                    {label}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {rows.map((row) => (
                <tr key={row.label}>
                  <th scope="row">{row.label}</th>
                  {row.values.map((value, at) => (
                    <td key={columns[at]}>
                      {value.main}
                      {value.small === null ? null : <small>{value.small}</small>}
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          </>
        ) : null}
        {counters.length > 0 ? (
          <tbody className="counts">
            {counters.map(([label, value]) => (
              <tr key={label}>
                <th scope="row">{label}</th>
                <td colSpan={Math.max(columns.length, 1)}>{value}</td>
              </tr>
            ))}
          </tbody>
        ) : null}
      </table>
      {areAtOdds(fault.kept.counters) ? <p>{T("Лічильники блока не сходяться між собою, тож покладатися на них не варто.")}</p> : null}
    </>
  );
}
