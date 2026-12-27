import { useDeferredValue, useEffect, useId, useMemo, useRef } from "react";
import { CauseLines } from "./CauseLines";
import { answerOf, complaintsOf, matching, only, type Answer, type Complaint, type Lead, type System } from "./causesView";
import { EngineField } from "./EngineField";
import type { EngineChoice } from "./Overview";
import { Empty, Head, type Go } from "./parts";
import type { SessionState } from "./session";
import type { View } from "./view";
import { counts, language, T } from "./words";

export interface CauseProps {
  state: SessionState;
  view: View | null;
  go: Go;
  engine: EngineChoice;
  /** The complaints ticked, in the order they were. */
  chosen: readonly string[];
  onChoose: (ids: string[]) => void;
  /** Every complaint, and not those alone that the car's codes speak of; before the person says, the codes decide. */
  all: boolean | null;
  onAll: (all: boolean) => void;
  /** What is typed in the search. */
  typed: string;
  onType: (typed: string) => void;
  onLead: (lead: Lead) => void;
}

/** The codes in a narrow column, and the causes under an advice: the first few, and how many more. */
const SHOWN = 4;
/** The complaints that stay in sight beside the title; more of them would leave the advice no room, and pass with it. */
const BESIDE = 2;
const inShort = (codes: readonly string[]): string =>
  codes.length === 0 ? "—" : codes.slice(0, SHOWN).join(", ") + (codes.length > SHOWN ? ` +${codes.length - SHOWN}` : "");

/** «Пошук причини»: what is wrong with the car at the left, what to check because of it at the right (ADR-0053). */
export function Cause({ state, view, go, engine, chosen, onChoose, all, onAll, typed, onType, onLead }: CauseProps) {
  const tongue = language();
  const { complaints, causes } = state;
  const systems = useMemo(
    () => (complaints === null || complaints === "failed" ? null : complaintsOf(complaints, tongue)),
    [complaints, tongue],
  );
  const byCodes = useMemo(() => only(systems ?? [], (row) => row.byCode), [systems]);
  const every = (all ?? false) || byCodes.length === 0;
  // The list may be long: it follows what is typed, and never holds the typing up.
  const asked = useDeferredValue(typed);
  const rows = useMemo(() => (every ? matching(systems ?? [], asked, tongue) : byCodes), [every, systems, byCodes, asked, tongue]);
  const picked = useMemo(() => {
    const known = new Map((systems ?? []).flatMap((one) => one.rows).map((row) => [row.id, row]));
    return chosen.map((id) => known.get(id)).filter((row) => row !== undefined);
  }, [systems, chosen]);
  const answer = useMemo(
    () => (causes === null || causes === "failed" || view === null ? null : answerOf(causes, view, tongue)),
    [causes, view, tongue],
  );
  if (view === null || state.stage < 3) {
    return (
      <>
        <Head page="cause" go={go} />
        <div className="panel">
          <Empty />
        </div>
      </>
    );
  }
  if (systems === null || systems.length === 0) {
    return (
      <>
        <Head page="cause" go={go} />
        <div className="panel">
          <Empty>
            {complaints === "failed"
              ? T("Перелік скарг не вдалося прочитати. Відкрийте сторінку ще раз.")
              : systems === null
                ? T("Складаю перелік скарг…")
                : T("Для цього авто скарг у даних немає.")}
          </Empty>
        </div>
      </>
    );
  }
  const tick = (id: string, on: boolean) => onChoose(on ? [...chosen, id] : chosen.filter((one) => one !== id));
  return (
    <>
      <Head page="cause" go={go} />
      <div className="split rtsplit prsplit">
        <div className="panel">
          <div className="panelhead">
            <h3>{T("Що не так з авто?")}</h3>
            {byCodes.length > 0 ? (
              <div className="seg" role="group" aria-label={T("Які скарги показати")}>
                <button
                  className="secondary"
                  type="button"
                  aria-pressed={!every}
                  onClick={() => {
                    onAll(false);
                    onType("");
                  }}
                >
                  {T("За кодами авто")}
                </button>
                <button className="secondary" type="button" aria-pressed={every} onClick={() => onAll(true)}>
                  {T("Усі скарги")}
                </button>
              </div>
            ) : null}
          </div>
          <input
            className="pickq causeq"
            type="text"
            value={typed}
            placeholder={T("Напишіть словами: не тягне, свистить, горить лампа")}
            aria-label={T("Пошук скарги")}
            onChange={(event) => {
              // What is typed is looked for among all of them.
              onType(event.target.value);
              if (event.target.value !== "") onAll(true);
            }}
          />
          {rows.length === 0 ? (
            <Empty>{T("Такої скарги в переліку немає. Спробуйте коротше або іншими словами.")}</Empty>
          ) : (
            <ComplaintTable systems={rows} chosen={chosen} onTick={tick} />
          )}
        </div>
        <Advice
          state={state}
          view={view}
          engine={engine}
          picked={picked}
          answer={answer}
          failed={causes === "failed"}
          onDrop={(id) => tick(id, false)}
          onLead={onLead}
        />
      </div>
    </>
  );
}

function ComplaintTable({ systems, chosen, onTick }: { systems: System[]; chosen: readonly string[]; onTick: (id: string, on: boolean) => void }) {
  const form = useId();
  return (
    <div className="tablewrap">
      <table className="data stack rttable causetable">
        <thead>
          <tr>
            <th className="pick">
              <span className="sr">{T("Вибір скарги")}</span>
            </th>
            <th>{T("Скарга")}</th>
            <th>{T("Коди авто")}</th>
          </tr>
        </thead>
        <tbody>
          {systems.flatMap(({ name, rows }) => [
            <tr className="grp" key={`grp-${rows[0].id}`}>
              <th colSpan={3} scope="colgroup">{`${name} · ${rows.length}`}</th>
            </tr>,
            ...rows.map((row) => {
              const on = chosen.includes(row.id);
              return (
                <tr className={on ? "sel" : undefined} key={row.id}>
                  <td className="pick" data-l="">
                    <label className="pickwrap">
                      <input
                        className="pickblock"
                        type="checkbox"
                        id={form + row.id}
                        checked={on}
                        onChange={(event) => onTick(row.id, event.target.checked)}
                        aria-labelledby={`${form}n${row.id}`}
                      />
                    </label>
                  </td>
                  <td data-l={T("Скарга")}>
                    <label className="causename" id={`${form}n${row.id}`} htmlFor={form + row.id}>
                      {row.name}
                    </label>
                  </td>
                  <td className="causecodes" data-l={T("Коди авто")}>
                    {inShort(row.codes)}
                  </td>
                </tr>
              );
            }),
          ])}
        </tbody>
      </table>
    </div>
  );
}

/** How much of what the car's blocks logged the complaint has to do with. */
function concernOf({ codes, concerned }: Answer, one: boolean): string {
  if (codes === 0) return T("Кодів в авто немає.");
  if (codes === 1) {
    if (concerned === 1) return one ? T("Цієї скарги стосується єдиний код авто.") : T("Вибраних скарг стосується єдиний код авто.");
    return one ? T("Єдиний код авто цієї скарги не стосується.") : T("Єдиний код авто вибраних скарг не стосується.");
  }
  const fill = {
    n: concerned,
    total: codes,
    codes: counts(codes, "коду", "кодів", "кодів"),
    concern: counts(concerned, "стосується", "стосуються", "стосуються"),
  };
  if (concerned === 0) return one ? T("Жоден з {total} {codes} авто цієї скарги не стосується.", fill) : T("Жоден з {total} {codes} авто вибраних скарг не стосується.", fill);
  return one ? T("Цієї скарги {concern} {n} з {total} {codes} авто.", fill) : T("Вибраних скарг {concern} {n} з {total} {codes} авто.", fill);
}

/** Where no code speaks of it, what is said is said to the complaint itself. */
function itselfOf({ concerned, parts, waiting, notDone }: Answer, one: boolean): string {
  if (parts.length === 0 && notDone !== "") return one ? T("До неї є лише те, чого DX не робить.") : T("До них є лише те, чого DX не робить.");
  if (parts.length === 0) return waiting > 0 ? "" : one ? T("Порад до неї в даних немає.") : T("Порад до них у даних немає.");
  if (concerned > 0) return "";
  return one ? T("Ось поради до неї самої.") : T("Ось поради до них самих.");
}

function Advice({
  state,
  view,
  engine,
  picked,
  answer,
  failed,
  onDrop,
  onLead,
}: {
  state: SessionState;
  view: View;
  engine: EngineChoice;
  picked: Complaint[];
  answer: Answer | null;
  failed: boolean;
  onDrop: (id: string) => void;
  onLead: (lead: Lead) => void;
}) {
  const box = useRef<HTMLDivElement>(null);
  // Another complaint is another answer, read from its beginning.
  const about = picked.map((one) => one.id).join();
  useEffect(() => {
    if (box.current) box.current.scrollTop = 0;
  }, [about]);
  const one = picked.length === 1;
  const waits = answer !== null && answer.waiting > 0 && state.named?.engine === null;
  const chips = (
    <div className="causechips">
      {picked.map(({ id, name }) => (
        <button className="causechip" type="button" key={id} aria-label={T("Прибрати скаргу «{name}»", { name })} onClick={() => onDrop(id)}>
          {name}
          <span aria-hidden="true">×</span>
        </button>
      ))}
    </div>
  );
  return (
    <div className="panel rtpanel" aria-live="polite" ref={box}>
      <div className="panelhead">
        <h3>{T("Що перевірити")}</h3>
        {picked.length > 0 && picked.length <= BESIDE ? chips : null}
      </div>
      {picked.length > BESIDE ? chips : null}
      {picked.length === 0 ? (
        <Empty>{T("Позначте ліворуч, що не так, і тут з’явиться, що перевірити.")}</Empty>
      ) : failed ? (
        <Empty>{T("Поради не вдалося прочитати. Відкрийте сторінку ще раз.")}</Empty>
      ) : answer === null ? (
        <Empty>{T("Складаю поради…")}</Empty>
      ) : (
        <>
          <p className="causesay">{[concernOf(answer, one), itselfOf(answer, one)].filter((words) => words !== "").join(" ")}</p>
          {answer.parts.map(({ turn, rows }) => (
            <section key={turn}>
              <div className="eyebrow">{turn}</div>
              <ol className="prsteps causes">
                {rows.map(({ no, kind, name, why, causes, lead }) => (
                  <li key={no}>
                    <span className="prno">{no}</span>
                    <span className="who">{kind}</span>
                    <div className="prsay">
                      <p>{name}</p>
                      <small>{why}</small>
                    </div>
                    {lead === null ? null : (
                      <button className="secondary detbtn" type="button" onClick={() => onLead(lead)}>
                        {lead.to === "fault" ? T("Деталі") : T("Відкрити")}
                      </button>
                    )}
                    <CauseLines causes={causes} most={SHOWN} />
                  </li>
                ))}
              </ol>
            </section>
          ))}
          {waits ? (
            <>
              <div className="eyebrow">{`${T("Залежать від двигуна")} · ${answer.waiting}`}</div>
              <p className="pronote">{T("У кожного двигуна свої поради. Вкажіть двигун, і вони з’являться тут.")}</p>
              <EngineField named={view.named} choice={engine} />
            </>
          ) : null}
          {answer.documents ? (
            <p className="pronote causenote">{T("Бюлетені — документи виробника. Їхній текст є лише в його сервісі: шукайте за номером.")}</p>
          ) : null}
          {answer.byConfiguration ? (
            <p className="pronote causenote">
              {T("Є поради й для обладнання, якого на авто може не бути: його конфігурацію не прочитано.")}
            </p>
          ) : null}
          <dl className="bfacts">
            {answer.notDone === "" ? null : (
              <>
                <dt>{T("DX цього не робить")}</dt>
                <dd>{answer.notDone}</dd>
              </>
            )}
            {answer.others.length === 0 ? null : (
              <>
                <dt>{T("Коди, що скарги не стосуються")}</dt>
                {answer.others.map((line) => (
                  <dd key={line}>{line}</dd>
                ))}
              </>
            )}
          </dl>
        </>
      )}
    </div>
  );
}
