import { useMemo } from "react";
import { useAtRow } from "./atRow";
import { EngineField } from "./EngineField";
import type { EngineChoice } from "./Overview";
import { Empty, Head, Sign, Stat, type Go } from "./parts";
import { ProcedureDetails, ProcedureTable } from "./Procedures";
import { noticeOf, proceduresOf, wholeOf, type Procedure } from "./proceduresView";
import { AFTER_SERVICE, KIND, listed, occasionSentence, procName, procsOf, stepSentences, withheldSentence, type Proc, type ProcKind } from "./routinesView";
import { readOver, type SessionState } from "./session";
import { nameOfBlock, type View } from "./view";
import { codes, counts, language, T, W } from "./words";

/** What the blocks run by themselves and DX runs with them, or SDD's procedures whole, to be read. */
export type ServiceTab = "run" | "whole";

export interface ServiceProps {
  state: SessionState;
  view: View;
  go: Go;
  engine: EngineChoice;
  tab: ServiceTab;
  onTab: (tab: ServiceTab) => void;
  /** The procedure whose details are open. */
  chosen: string | null;
  onChoose: (key: string | null) => void;
  /** The whole one whose steps are open. */
  whole: string | null;
  onWhole: (key: string | null) => void;
  /** To a whole procedure from the reset that is a step of it. */
  onShow: (key: string) => void;
  onRun: (proc: Proc, name: string, by: HTMLElement) => void;
  onPro: (by: HTMLElement) => void;
  /** Read these blocks' codes again over the link in hand (2026-12-22). */
  onRefresh: (blocks: string[]) => void;
}

const NOTICE = W("Перелік процедур визначається автомобілем та його комплектацією.");
const ORDER: ProcKind[] = ["S", "L", "C", "R"];

/** The blocks that answered the check: their procedures, and no one else's. */
function answeredOf(state: SessionState) {
  return state.order.filter((entry) => state.answers.get(entry.ecuFamily)?.state === "SUCCEEDED");
}

/** The same work as SDD does it whole: by the routine itself, or by what a person looks for it under. */
const entireOf = (proc: Proc, all: readonly Procedure[]): Procedure | undefined =>
  wholeOf(proc.block, proc.routine, all) ?? AFTER_SERVICE.filter((one) => one.fits(proc)).flatMap((one) => all.filter(one.whole))[0];

const Fact = ({ label, value }: { label: string; value: string }) => (
  <>
    <dt>{T(label)}</dt>
    <dd>{value}</dd>
  </>
);

function Details({
  view,
  all,
  proc,
  entire,
  engine,
  isLocked,
  able,
  fresh,
  refreshing,
  onChoose,
  onShow,
  onRun,
  onPro,
  onRefresh,
}: {
  view: View;
  all: Proc[];
  proc: Proc | undefined;
  /** The whole procedure this one is part of, or is done by. */
  entire: Procedure | undefined;
  /** The person has what is free, and this one is of Professional. */
  isLocked: boolean;
  able: boolean;
  fresh: boolean;
  refreshing: boolean;
  onShow: (key: string) => void;
} & Pick<ServiceProps, "engine" | "onChoose" | "onRun" | "onPro" | "onRefresh">) {
  if (proc === undefined) {
    return (
      <>
        <div className="panelhead">
          <h3>{T("Обрана процедура")}</h3>
        </div>
        <div className="empty">{T("Оберіть процедуру в переліку: «Деталі».")}</div>
      </>
    );
  }
  const block = view.blocks.find((one) => one.id === proc.block);
  const plan = proc.plan;
  const when = (plan?.occasions ?? []).map(occasionSentence);
  const before = stepSentences(plan?.before ?? []);
  const after = stepSentences(plan?.after ?? [], (plan?.before ?? []).includes("GEAR_PARK"));
  return (
    <>
      <div className="panelhead">
        <h3>{procName(proc, all)}</h3>
        <Sign className="pickclose" says={T("Зняти вибір процедури")} onClick={() => onChoose(null)}>
          ×
        </Sign>
      </div>
      <dl className="bfacts">
        <Fact label="Блок" value={`${proc.block} — ${block?.name ?? ""}`} />
        <Fact label="Що станеться" value={T(KIND[proc.kind].what)} />
        {proc.seconds ? <Fact label="Триває" value={`${proc.seconds} ${T("с")}`} /> : null}
        {when.length ? <Fact label="Коли потрібно" value={when.join(" ")} /> : null}
      </dl>
      {before.length ? (
        <>
          <div className="eyebrow">{T("Перед запуском")}</div>
          <ol className="steps">
            {before.map((line, at) => (
              <li key={at}>{line}</li>
            ))}
          </ol>
        </>
      ) : null}
      {after.length ? (
        <>
          <div className="eyebrow">{T("Після процедури")}</div>
          <ol className="steps">
            {after.map((line, at) => (
              <li key={at}>{line}</li>
            ))}
          </ol>
        </>
      ) : null}
      {proc.held ? (
        <>
          <p className="pronote">{withheldSentence("ENGINE_NOT_STATED")}</p>
          <EngineField named={view.named} choice={engine} />
        </>
      ) : proc.withheld !== null ? (
        <>
          <p className="pronote">{withheldSentence(proc.withheld)}</p>
          {entire === undefined ? null : (
            <button className="primary" type="button" onClick={() => onShow(entire.key)}>
              {T("Показати всі кроки")}
            </button>
          )}
        </>
      ) : isLocked ? (
        <>
          <p className="pronote">{T("Ця процедура — у Pro.")}</p>
          <button className="primary" type="button" onClick={(event) => onPro(event.currentTarget)}>
            {T("Перейти на Pro")}
          </button>
        </>
      ) : able && !fresh ? (
        <>
          <p className="pronote">{T("Кабель під’єднали до авто знову після читання: щоб запустити процедуру, прочитайте коди блока знову.")}</p>
          <button className="primary" type="button" disabled={refreshing} onClick={() => onRefresh([proc.block])}>
            {T("Прочитати коди знову")}
          </button>
        </>
      ) : (
        <button className="primary" type="button" disabled={!able} onClick={(event) => onRun(proc, procName(proc, all), event.currentTarget)}>
          {T("Запустити")}
        </button>
      )}
    </>
  );
}

/** The first list's frame: opened from a cause to look at, it stands at that row. */
const OwnList = ({ children }: { children: React.ReactNode }) => (
  <div className="tablewrap" ref={useAtRow("tr.sel")}>
    {children}
  </div>
);

export function Service({ state, view, go, engine, tab, onTab, chosen, onChoose, whole, onWhole, onShow, onRun, onPro, onRefresh }: ServiceProps) {
  const answered = useMemo(() => answeredOf(state), [state]);
  const everything = useMemo(() => procsOf(answered, state.configuration?.routines), [answered, state.configuration]);
  const all = useMemo(() => everything.filter(listed), [everything]);
  const tongue = language();
  const { procedures } = state;
  const list = useMemo(
    () => (procedures === null || procedures === "failed" ? null : proceduresOf(procedures, tongue)),
    [procedures, tongue],
  );
  const why =
    everything.length > 0
      ? null
      : answered.length > 0
        ? T("Для блоків, що відповіли, процедур у даних немає.")
        : view.blocks.every((block) => block.state === "notread")
          ? T("Блоки цього авто поки не читаємо.")
          : T("Жоден блок не відповів.");
  const steps = list?.all ?? [];
  if (why !== null && steps.length === 0) {
    return (
      <>
        <Head page="tests" go={go} />
        <div className="panel">
          <div className="empty">{why}</div>
        </div>
      </>
    );
  }
  const by = (kind: ProcKind) => all.filter((proc) => proc.kind === kind);
  const tests = by("S");
  const resets = all.filter((proc) => proc.kind !== "S");
  const kinds = (
    [
      ["L", W("навчені значення")],
      ["C", W("лічильники")],
      ["R", W("записи")],
    ] as const
  )
    .filter(([kind]) => by(kind).length)
    .map(([kind, word]) => `${by(kind).length} — ${T(word)}`)
    .join(" · ");
  const faultBlocks = new Set(view.faults.map((fault) => fault.block)).size;
  // What a person looks for after the car's own maintenance, in his words: those procedures stand there, and not again below.
  const service = AFTER_SERVICE.map((one) => ({ ...one, procs: everything.filter(one.fits), entire: steps.find(one.whole) }));
  const shown = new Set(service.flatMap((one) => one.procs.map((proc) => proc.key)));
  const selected = everything.find((proc) => proc.key === chosen);
  const row = (proc: Proc, label?: string) => {
    const block = view.blocks.find((one) => one.id === proc.block);
    const on = selected?.key === proc.key;
    return (
      <tr key={`${label ?? ""}${proc.key}`} className={on ? "sel" : undefined}>
        <td data-l={T("Блок")}>
          {proc.block}
          <small>{block?.name ?? ""}</small>
        </td>
        <td data-l={T("Процедура")}>
          {label === undefined ? procName(proc, everything) : label}
          {proc.pro && !state.isPro && proc.withheld === null ? <span className="promark">PRO</span> : null}
          {label !== undefined ? <small>{procName(proc, everything)}</small> : null}
          {proc.held ? <small>{T("двигун не визначено")}</small> : proc.withheld !== null ? <small>{T("не запускаємо")}</small> : null}
        </td>
        <td className="num" data-l={T("Триває")}>
          {proc.seconds ? `${proc.seconds} ${T("с")}` : "—"}
        </td>
        <td data-l="">
          <button className="secondary detbtn" type="button" aria-pressed={on} onClick={() => onChoose(on ? null : proc.key)}>
            {T("Деталі")}
          </button>
        </td>
      </tr>
    );
  };
  const group = (kind: ProcKind) => {
    const list = by(kind).filter((proc) => !shown.has(proc.key));
    if (!list.length) return null;
    return [
      <tr className="grp" key={`grp-${kind}`}>
        <th colSpan={4} scope="colgroup">{`${T(KIND[kind].group)} · ${list.length}`}</th>
      </tr>,
      ...list.map((proc) => row(proc)),
    ];
  };
  // Where the block has no reset of its own for it, SDD's whole procedure stands in its place.
  const entireRow = (id: string, label: string, one: Procedure) => (
    <tr key={id}>
      <td data-l={T("Блок")}>
        {one.blocks.join(", ")}
        <small>{one.blocks.map((block) => nameOfBlock(view, block)).join(", ")}</small>
      </td>
      <td data-l={T("Процедура")}>
        {label}
        <small>{one.name}</small>
        <small>{T("лише показуємо")}</small>
      </td>
      <td className="num" data-l={T("Триває")}>
        —
      </td>
      <td data-l="">
        <button className="secondary detbtn" type="button" onClick={() => onShow(one.key)}>
          {T("Деталі")}
        </button>
      </td>
    </tr>
  );
  const planned = (words: string) => (
    <tr className="plan" key={words}>
      <td data-l={T("Блок")}>—</td>
      <td data-l={T("Процедура")}>{T(words)}</td>
      <td data-l={T("Триває")}>—</td>
      <td data-l="">
        <span className="state plan">{T("у планах")}</span>
      </td>
    </tr>
  );
  const own = (
    <OwnList>
      <table className="data stack rttable proctable">
        <thead>
          <tr>
            <th className="by">{T("Блок")}</th>
            <th>{T("Процедура")}</th>
            <th className="num">{T("Триває")}</th>
            <th className="det">
              <span className="sr">{T("Деталі")}</span>
            </th>
          </tr>
        </thead>
        <tbody>
          <tr className="grp">
            <th colSpan={4} scope="colgroup">
              {T("Після обслуговування")}
            </th>
          </tr>
          {service.flatMap((one) => {
            if (one.procs.length) return one.procs.map((proc) => row(proc, T(one.words)));
            if (one.entire !== undefined) return [entireRow(one.id, T(one.words), one.entire)];
            return [
              <tr className="plan" key={one.id}>
                <td data-l={T("Блок")}>—</td>
                <td data-l={T("Процедура")}>
                  {T(one.words)}
                  <small>{T("для цього авто немає")}</small>
                </td>
                <td data-l={T("Триває")}>—</td>
                <td data-l="" />
              </tr>,
            ];
          })}
          {ORDER.map(group)}
          <tr className="grp">
            <th colSpan={4} scope="colgroup">
              {T("У планах")}
            </th>
          </tr>
          {planned(W("Активні тести — керування виконавчими механізмами"))}
        </tbody>
      </table>
      <div className="notice in">{T(NOTICE)}</div>
    </OwnList>
  );
  return (
    <>
      <Head page="tests" go={go} />
      <div className="stats">
        <Stat label="Самотести" value={tests.length} words={[counts(tests.length, "блок може перевірити себе", "блоки можуть перевірити себе", "блоків можуть перевірити себе")]} />
        <Stat label="Скидання" value={resets.length} words={[kinds || T("для цього авто немає")]} />
        <div className="stat">
          <div className="eyebrow">{T("Стирання кодів")}</div>
          <strong className={view.faults.length ? undefined : "word"}>{view.faults.length ? codes(view.faults.length) : T("кодів немає")}</strong>
          <small>
            {view.faults.length ? (
              <>
                {T("у {n} {where}", { n: faultBlocks, where: counts(faultBlocks, "блоці", "блоках", "блоках") })}{" "}
                <button className="tilelink" type="button" onClick={() => go("faults")}>
                  {T("До несправностей →")}
                </button>
              </>
            ) : (
              T("стирати нічого")
            )}
          </small>
        </div>
        <Stat
          label="Калібрування та сервіс"
          value={list === null ? "—" : steps.length}
          words={[
            list !== null && steps.length === 0
              ? T("для цього авто немає")
              : // Not counted yet, they are spoken of as several.
                T("{what} цього авто, крок за кроком", { what: counts(steps.length || 2, "процедура", "процедури", "процедур") }),
          ]}
        />
      </div>
      <div className={tab === "run" ? "split rtsplit prsplit runs" : "split rtsplit prsplit"}>
        <div className="panel">
          <div className="panelhead prochead">
            <h3>{T("Процедури цього авто")}</h3>
            <div className="seg" role="group" aria-label={T("Що показати")}>
              <button className="secondary" type="button" aria-pressed={tab === "run"} onClick={() => onTab("run")}>
                {T("Самотести й скидання")}
              </button>
              <button className="secondary" type="button" aria-pressed={tab === "whole"} onClick={() => onTab("whole")}>
                {T("Калібрування та сервіс")}
              </button>
            </div>
          </div>
          {tab === "run" ? (
            why === null ? (
              own
            ) : (
              <Empty>{why}</Empty>
            )
          ) : list !== null && steps.length > 0 ? (
            <ProcedureTable list={list} view={view} chosen={whole} onChoose={onWhole} />
          ) : (
            <Empty>
              {list !== null
                ? T("Для цього авто таких процедур у даних немає.")
                : procedures === "failed"
                  ? T("Перелік процедур не вдалося прочитати. Відкрийте сторінку ще раз.")
                  : T("Складаю перелік процедур…")}
            </Empty>
          )}
        </div>
        <div className="panel rtpanel" aria-live="polite">
          {tab === "whole" && list !== null ? (
            <ProcedureDetails list={list} view={view} chosen={whole} onChoose={onWhole} />
          ) : (
            <Details
              view={view}
              all={everything}
              proc={tab === "run" ? selected : undefined}
              entire={selected === undefined ? undefined : entireOf(selected, steps)}
              engine={engine}
              isLocked={selected !== undefined && selected.pro && !state.isPro}
              able={state.stage === 3 && state.connected && state.here}
              fresh={selected === undefined || readOver(state, selected.block)}
              refreshing={state.refreshing !== null}
              onChoose={onChoose}
              onShow={onShow}
              onRun={onRun}
              onPro={onPro}
              onRefresh={onRefresh}
            />
          )}
        </div>
      </div>
      <div className="notice">{tab === "whole" && list !== null ? noticeOf(list) : T(NOTICE)}</div>
    </>
  );
}
