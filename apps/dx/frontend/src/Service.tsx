import { useMemo } from "react";
import { EngineField } from "./EngineField";
import type { EngineChoice } from "./Overview";
import { Empty, Head, Stat, type Go } from "./parts";
import { AFTER_SERVICE, KIND, listed, occasionSentence, procName, procsOf, stepSentences, withheldSentence, type Proc, type ProcKind } from "./routinesView";
import { readOver, type SessionState } from "./session";
import type { View } from "./view";
import { codes, counts, T, W } from "./words";

export interface ServiceProps {
  state: SessionState;
  view: View | null;
  go: Go;
  engine: EngineChoice;
  /** The procedure whose details are open. */
  chosen: string | null;
  onChoose: (key: string | null) => void;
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
  engine,
  able,
  fresh,
  refreshing,
  onChoose,
  onRun,
  onPro,
  onRefresh,
}: { view: View; all: Proc[]; proc: Proc | undefined; able: boolean; fresh: boolean; refreshing: boolean } & Pick<
  ServiceProps,
  "engine" | "onChoose" | "onRun" | "onPro" | "onRefresh"
>) {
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
        <button className="pickclose" type="button" aria-label={T("Зняти вибір процедури")} onClick={() => onChoose(null)}>
          ×
        </button>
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
        <p className="pronote">{withheldSentence(proc.withheld)}</p>
      ) : proc.pro ? (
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

export function Service({ state, view, go, engine, chosen, onChoose, onRun, onPro, onRefresh }: ServiceProps) {
  const answered = useMemo(() => answeredOf(state), [state]);
  const everything = useMemo(() => procsOf(answered, state.configuration?.routines), [answered, state.configuration]);
  const all = useMemo(() => everything.filter(listed), [everything]);
  if (view === null || state.stage < 3) {
    return (
      <>
        <Head page="tests" go={go} />
        <div className="panel">
          <Empty />
        </div>
      </>
    );
  }
  if (everything.length === 0) {
    const why =
      answered.length > 0
        ? T("Для блоків, що відповіли, процедур у даних немає.")
        : view.blocks.every((block) => block.state === "notread")
          ? T("Блоки цього авто поки не читаємо.")
          : T("Жоден блок не відповів.");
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
  const service = AFTER_SERVICE.map((one) => ({ ...one, procs: everything.filter(one.fits) }));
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
          {proc.pro && proc.withheld === null ? <span className="promark">PRO</span> : null}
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
        <Stat label="Активні тести й адаптації" value={T("у планах")} words={[T("керування механізмами, навчання й калібрування")]} tone="muted word" />
      </div>
      <div className="split rtsplit">
        <div className="panel">
          <div className="panelhead">
            <h3>{T("Процедури цього авто")}</h3>
            <span className="muted" style={{ fontSize: 12 }}>
              {`${all.length} ${counts(all.length, "процедура", "процедури", "процедур")}`}
            </span>
          </div>
          <div className="tablewrap">
            <table className="data stack rttable">
              <thead>
                <tr>
                  <th>{T("Блок")}</th>
                  <th>{T("Процедура")}</th>
                  <th>{T("Триває")}</th>
                  <th>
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
                {service.flatMap((one) =>
                  one.procs.length
                    ? one.procs.map((proc) => row(proc, T(one.words)))
                    : [
                        <tr className="plan" key={one.id}>
                          <td data-l={T("Блок")}>—</td>
                          <td data-l={T("Процедура")}>
                            {T(one.words)}
                            <small>{T("для цього авто немає")}</small>
                          </td>
                          <td data-l={T("Триває")}>—</td>
                          <td data-l="" />
                        </tr>,
                      ],
                )}
                {ORDER.map(group)}
                <tr className="grp">
                  <th colSpan={4} scope="colgroup">
                    {T("У планах")}
                  </th>
                </tr>
                {planned(W("Активні тести — керування виконавчими механізмами"))}
                {planned(W("Адаптації та калібрування"))}
              </tbody>
            </table>
            <div className="notice in">{T(NOTICE)}</div>
          </div>
        </div>
        <div className="panel rtpanel" aria-live="polite">
          <Details
            view={view}
            all={everything}
            proc={selected}
            engine={engine}
            able={state.stage === 3 && state.connected && state.here}
            fresh={selected === undefined || readOver(state, selected.block)}
            refreshing={state.refreshing !== null}
            onChoose={onChoose}
            onRun={onRun}
            onPro={onPro}
            onRefresh={onRefresh}
          />
        </div>
      </div>
      <div className="notice">{T(NOTICE)}</div>
    </>
  );
}
