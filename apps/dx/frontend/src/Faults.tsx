import { Fragment } from "react";
import { Empty, FaultPill, Head, type Go } from "./parts";
import { noCodes } from "./sayings";
import { readOver, type SessionState } from "./session";
import type { Block, Fault, View } from "./view";
import { codes, inBlocks, T } from "./words";

export interface FaultsProps {
  state: SessionState;
  view: View | null;
  go: Go;
  /** The blocks ticked; none means all that can be cleared. */
  ticked: ReadonlySet<string>;
  onTick: (block: string, on: boolean) => void;
  /** The code whose words are open: "PCM|P0171-00". */
  open: string | null;
  onOpen: (key: string | null) => void;
  onClear: (opener: HTMLElement, blocks: string[], chosen: boolean) => void;
  /** Read these blocks' codes again over the link in hand (2026-12-22). */
  onRefresh: (blocks: string[]) => void;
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

export function Faults({ state, view, go, ticked, onTick, open, onOpen, onClear, onRefresh }: FaultsProps) {
  const groups = view === null ? [] : grouped(view);
  const able = state.stage === 3 && state.connected && state.here;
  if (view === null || groups.length === 0) {
    return (
      <>
        <Head page="faults" go={go} />
        <div className="panel">
          {view === null ? (
            <Empty />
          ) : (
            <>
              <div className="panelhead">
                <h3>{T("Коди несправностей")}</h3>
              </div>
              <Empty>{noCodes(view, state)}</Empty>
              {able ? <ReadAgain state={state} stale={[]} onRefresh={onRefresh} /> : null}
            </>
          )}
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
  return (
    <>
      <Head page="faults" go={go} />
      <div className="panel">
        <div className="panelhead">
          <h3>{T("{codes} у {n} {where}", { codes: codes(view.faults.length), n: groups.length, where: inBlocks(groups.length) })}</h3>
        </div>
        <div className="tablewrap">
          <table className="data stack faulttable">
            <thead>
              <tr>
                <th className="pick">
                  <span className="sr">{T("Вибір блоку")}</span>
                </th>
                <th>{T("Блок")}</th>
                <th>{T("Код")}</th>
                <th>{T("Опис")}</th>
                <th>{T("Стан")}</th>
              </tr>
            </thead>
            <tbody>
              {groups.map((group) => (
                <GroupRows
                  key={group.block.id}
                  group={group}
                  able={able && !group.block.viaGateway}
                  ticked={ticked.has(group.block.id)}
                  onTick={onTick}
                  open={open}
                  onOpen={onOpen}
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

function GroupRows({
  group,
  able,
  ticked,
  onTick,
  open,
  onOpen,
}: { group: Group; able: boolean; ticked: boolean } & Pick<FaultsProps, "onTick" | "open" | "onOpen">) {
  const { block, faults } = group;
  const rows = faults.map((fault, at) => {
    const key = `${fault.block}|${fault.code}|${at}`;
    const told = fault.means !== null || fault.todo !== null;
    return { fault, key, told, open: told && open === key };
  });
  const span = rows.reduce((count, row) => count + (row.open ? 2 : 1), 0);
  return (
    <>
      {rows.map(({ fault, key, told, open: isOpen }, at) => (
        <Fragment key={key}>
          <tr className={[ticked ? "sel" : "", isOpen ? "open" : ""].filter(Boolean).join(" ")}>
            {at === 0 ? (
              <>
                <td className="pick" rowSpan={span} data-l="">
                  {able ? (
                    <label className="pickwrap">
                      <input
                        type="checkbox"
                        className="pickblock"
                        checked={ticked}
                        onChange={(event) => onTick(block.id, event.target.checked)}
                      />
                      <span className="sr">{T("Вибрати блок {id}", { id: block.id })}</span>
                    </label>
                  ) : null}
                </td>
                <td rowSpan={span} data-l={T("Блок")}>
                  {block.id}
                  <small>{block.name}</small>
                </td>
              </>
            ) : null}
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
            <td data-l={T("Стан")}>
              <FaultPill state={fault.state} />
            </td>
          </tr>
          {isOpen ? (
            <tr className={ticked ? "explain sel" : "explain"}>
              <td colSpan={3} data-l="">
                {fault.means !== null ? (
                  <>
                    <h4>{T("Що це означає")}</h4>
                    <p>{fault.means}</p>
                  </>
                ) : null}
                {fault.todo !== null ? (
                  <>
                    <h4>{T("Що робити")}</h4>
                    <p>{fault.todo}</p>
                  </>
                ) : null}
              </td>
            </tr>
          ) : null}
        </Fragment>
      ))}
    </>
  );
}
