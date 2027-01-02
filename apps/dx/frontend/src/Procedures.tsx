import { useAtRow } from "./atRow";
import { Sign } from "./parts";
import { noticeOf, numbers, type Choice, type Procedure, type Procedures, type Step } from "./proceduresView";
import { show } from "./show/show";
import { nameOfBlock, type View } from "./view";
import { useWindow } from "./window";
import { counts, T, W } from "./words";


/** Where the list has half of a laptop's page: a column of the steps would leave the names no room. */
const LAPTOP = "screen and (min-width:1051px) and (max-width:1599px)";

/** Its name, and which it is of those the data has under the same one. */
const nameOf = (one: Procedure): string => (one.way === null ? one.name : `${one.name} · ${T("варіант {n}", { n: one.way })}`);

/** «Калібрування та сервіс»: SDD's service procedures of the car by its systems, one row each (ADR-0051). */
export function ProcedureTable({
  list,
  view,
  chosen,
  onChoose,
}: {
  list: Procedures;
  view: View;
  chosen: string | null;
  onChoose: (key: string | null) => void;
}) {
  const box = useAtRow("tr.sel");
  const under = useWindow(LAPTOP);
  const across = under ? 3 : 4;
  const button = (key: string) => (
    <button className="secondary detbtn" type="button" aria-pressed={chosen === key} onClick={() => onChoose(chosen === key ? null : key)}>
      {T("Деталі")}
    </button>
  );
  return (
    <div className="tablewrap" ref={box}>
      <table className="data stack rttable proctable">
        <thead>
          <tr>
            <th className="by">{T("Блок")}</th>
            <th>{T("Процедура")}</th>
            {under ? null : <th className="num">{T("Кроків")}</th>}
            <th className="det">
              <span className="sr">{T("Деталі")}</span>
            </th>
          </tr>
        </thead>
        <tbody>
          {list.groups.flatMap(({ name, procedures }) => [
            <tr className="grp" key={`grp-${name}`}>
              <th colSpan={across} scope="colgroup">{`${name} · ${procedures.length}`}</th>
            </tr>,
            ...procedures.map((one) => (
              <tr className={chosen === one.key ? "sel" : undefined} key={one.key}>
                <td data-l={T("Блок")}>
                  {one.blocks.join(", ") || "—"}
                  <small>{one.blocks.map((id) => nameOfBlock(view, id)).join(", ")}</small>
                </td>
                <td data-l={T("Процедура")}>
                  {nameOf(one)}
                  {under || one.locked.length ? (
                    <small>
                      {[
                        ...(under ? [`${one.length} ${counts(one.length, "крок", "кроки", "кроків")}`] : []),
                        ...(one.locked.length ? [T("потрібен захищений доступ")] : []),
                      ].join(" · ")}
                    </small>
                  ) : null}
                </td>
                {under ? null : (
                  <td className="num" data-l={T("Кроків")}>
                    {one.length}
                  </td>
                )}
                <td data-l="">{button(one.key)}</td>
              </tr>
            )),
          ])}
        </tbody>
      </table>
      <div className="notice in">{noticeOf(list)}</div>
    </div>
  );
}

/** A choice: what is chosen at the left, and what is done then beside it. */
function Choices({ list }: { list: Choice[] }) {
  if (list.every((one) => one.steps.length === 0 && one.then === null))
    return (
      <ul className="prpick">
        {list.map((one, at) => (
          <li key={at}>{one.label}</li>
        ))}
      </ul>
    );
  return list.map((one, at) => (
    <div className="propt" key={at}>
      <span className="prlab">{one.label}</span>
      {one.then === null ? <Steps list={one.steps} /> : <span className="muted">{one.then}</span>}
    </div>
  ));
}

function Steps({ list }: { list: Step[] }) {
  return (
    <ol className="prsteps">
      {list.map((step, at) => (
        <li key={at}>
          <span className="prno">{step.no}</span>
          <span className="who">{step.who}</span>
          <div className="prsay">
            {step.lines.map((line, n) => (
              <p key={n}>{line}</p>
            ))}
          </div>
          <Choices list={step.choices} />
        </li>
      ))}
    </ol>
  );
}

/** A procedure from its first step to its last, to be read. */
export function ProcedureDetails({
  list,
  view,
  chosen,
  onChoose,
}: {
  list: Procedures;
  view: View;
  chosen: string | null;
  onChoose: (key: string | null) => void;
}) {
  const one = list.all.find(({ key }) => key === chosen);
  if (one === undefined)
    return (
      <>
        <div className="panelhead">
          <h3>{T("Обрана процедура")}</h3>
        </div>
        <div className="empty">{T("Оберіть процедуру в переліку: «Деталі».")}</div>
      </>
    );
  return (
    <>
      <div className="panelhead">
        <h3>{nameOf(one)}</h3>
        <Sign className="pickclose" says={T("Зняти вибір процедури")} onClick={() => onChoose(null)}>
          ×
        </Sign>
      </div>
      <dl className="bfacts">
        {one.blocks.length ? (
          <>
            <dt>{T(one.blocks.length > 1 ? W("Блоки") : W("Блок"))}</dt>
            {one.blocks.map((id) => (
              <dd key={id}>{`${id} — ${nameOfBlock(view, id)}`}</dd>
            ))}
          </>
        ) : null}
        {one.why === "" ? null : (
          <>
            <dt>{T("Навіщо")}</dt>
            <dd>{one.why}</dd>
          </>
        )}
      </dl>
      {one.way === null ? null : (
        <p className="pronote">{T("У даних є кілька варіантів цієї процедури: який потрібен, залежить від комплектації або року авто.")}</p>
      )}
      <div className="eyebrow">{T("Кроки")}</div>
      {show() === null ? <Steps list={one.steps} /> : <p className="pronote">{T("Самі кроки — у програмі.")}</p>}
      {one.fails.length || one.manyFails ? (
        <>
          <div className="eyebrow">{T("Якщо не вийшло")}</div>
          <div className="prfail">
            {one.fails.map((line, at) => (
              <p key={at}>{line}</p>
            ))}
            {one.manyFails ? <p>{T("Якщо щось не так, процедура називає причину й що перевірити.")}</p> : null}
          </div>
        </>
      ) : null}
      <p className="pronote">{T("Поки лише показуємо, запуск — у планах.")}</p>
      {one.locked.length ? (
        <p className="pronote">
          {one.locked.length > 1
            ? T("Кроки {list} потребують захищеного доступу, а його ProwlOne DX не відкриває.", { list: numbers(one.locked) })
            : T("Крок {n} потребує захищеного доступу, а його ProwlOne DX не відкриває.", { n: one.locked[0] })}
        </p>
      ) : null}
    </>
  );
}
