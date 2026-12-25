import { Fragment, useEffect } from "react";
import { configOf, softwareOf, type ConfigGroup, type SoftwareRow } from "./configView";
import { Empty, Head, Stat, type Go } from "./parts";
import type { SessionState } from "./session";
import { ANSWERED, type View } from "./view";
import { counts, T, W } from "./words";

export type ConfigTab = "cfg" | "sw";

export interface ConfigurationProps {
  state: SessionState;
  view: View | null;
  go: Go;
  tab: ConfigTab;
  onTab: (tab: ConfigTab) => void;
  /** The row whose details are open: "c:<block>|<parameter>" or "s:<block>". */
  chosen: string | null;
  onChoose: (key: string | null) => void;
  /** The page is open: what the blocks say they are is read, once a car. */
  onOpen: () => void;
}

const NOTICE = W("Окремий робочий простір для операцій запису. Перед запуском — перевірка сумісності, живлення, зв’язку та відповідних умов процедури.");

const Notice = ({ inside }: { inside?: boolean }) => <div className={inside ? "notice in" : "notice"}>{T(NOTICE)}</div>;

/** What a person cannot do here yet, and keeps the room for. */
const Later = () => (
  <p className="pgnote">
    <span className="state plan">{T("у планах")}</span>
    <span className="promark">PRO</span>
  </p>
);

/** Why there is no configuration to show. */
function configWhy(state: SessionState, view: View): string {
  const configuration = state.configuration;
  if (configuration === null || configuration.scheme === null) return T("Для цього авто схеми конфігурації в даних немає.");
  const keeper = view.blocks.find((block) => block.id === configuration.masterModule);
  if (keeper !== undefined && (keeper.state === "notread" || keeper.state === "gate")) return T("Конфігурацію цього авто поки не читаємо.");
  return T("Блок, який зберігає конфігурацію, не відповів.");
}

function ConfigTable({ groups, chosen, onChoose }: { groups: ConfigGroup[]; chosen: string | null; onChoose: (key: string) => void }) {
  return (
    <div className="tablewrap">
      <table className="data stack pgtable">
        <thead>
          <tr>
            <th>{T("Параметр")}</th>
            <th>{T("Значення")}</th>
            <th>
              <span className="sr">{T("Деталі")}</span>
            </th>
          </tr>
        </thead>
        <tbody>
          {groups.map((group) => (
            <Fragment key={group.key}>
              {group.solo ? null : (
                <tr className="grp">
                  <th colSpan={3} scope="colgroup">
                    {group.title}
                  </th>
                </tr>
              )}
              {group.rows.map((row) => {
                const key = `c:${row.key}`;
                const on = chosen === key;
                return (
                  <tr key={row.key} className={on ? "sel" : undefined}>
                    <td data-l={T("Параметр")}>{row.title}</td>
                    <td data-l={T("Значення")}>{row.fitted ? T("встановлено") : row.value}</td>
                    <td data-l="">
                      <button className="secondary detbtn" type="button" aria-pressed={on} onClick={() => onChoose(key)}>
                        {T("Деталі")}
                      </button>
                    </td>
                  </tr>
                );
              })}
            </Fragment>
          ))}
        </tbody>
      </table>
      <Notice inside />
    </div>
  );
}

function SoftwareTable({ rows, view, chosen, onChoose }: { rows: SoftwareRow[]; view: View; chosen: string | null; onChoose: (key: string) => void }) {
  return (
    <div className="tablewrap">
      <table className="data stack pgtable">
        <thead>
          <tr>
            <th>{T("Блок")}</th>
            <th>{T("Збірка")}</th>
            <th>{T("Програма")}</th>
            <th>{T("Каталог JLR")}</th>
            <th>
              <span className="sr">{T("Деталі")}</span>
            </th>
          </tr>
        </thead>
        <tbody>
          {rows.map((row) => {
            const key = `s:${row.block}`;
            const on = chosen === key;
            return (
              <tr key={row.block} className={on ? "sel" : undefined}>
                <td data-l={T("Блок")}>
                  {row.block}
                  <small>{view.blocks.find((block) => block.id === row.block)?.name ?? ""}</small>
                </td>
                <td className="num" data-l={T("Збірка")}>
                  {row.assembly}
                </td>
                <td className="num" data-l={T("Програма")}>
                  {row.software ?? "—"}
                </td>
                <td data-l={T("Каталог JLR")}>
                  <span className={`pill ${row.agrees ? "green" : "amber"}`}>{T(row.agrees ? "як у каталозі" : "відрізняється")}</span>
                </td>
                <td data-l="">
                  <button className="secondary detbtn" type="button" aria-pressed={on} onClick={() => onChoose(key)}>
                    {T("Деталі")}
                  </button>
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
      <Notice inside />
    </div>
  );
}

function Details({ chosen, groups, rows, view, onChoose }: { chosen: string | null; groups: ConfigGroup[]; rows: SoftwareRow[]; view: View; onChoose: (key: string | null) => void }) {
  const close = (
    <button className="pickclose" type="button" aria-label={T("Зняти вибір")} onClick={() => onChoose(null)}>
      ×
    </button>
  );
  const nothing = (
    <>
      <div className="panelhead">
        <h3>{T("Обране")}</h3>
      </div>
      <Empty>{T("Оберіть рядок у переліку: «Деталі».")}</Empty>
    </>
  );
  if (chosen === null) return nothing;
  if (chosen.startsWith("c:")) {
    const group = groups.find((one) => one.rows.some((row) => `c:${row.key}` === chosen));
    const row = group?.rows.find((one) => `c:${one.key}` === chosen);
    if (group === undefined || row === undefined) return nothing;
    return (
      <>
        <div className="panelhead">
          <h3>{row.title}</h3>
          {close}
        </div>
        <dl className="bfacts">
          <dt>{T("Група")}</dt>
          <dd>{group.title}</dd>
          <dt>{T("Значення")}</dt>
          <dd>{row.fitted ? T("встановлено") : row.value}</dd>
        </dl>
        {row.options.length ? (
          <>
            <div className="eyebrow">{T("Можливі значення")}</div>
            <ul className="optlist">
              {row.options.map((option, at) => (
                <li key={`${option.text}|${at}`} className={option.current ? "cur" : undefined}>
                  {option.text}
                </li>
              ))}
            </ul>
          </>
        ) : null}
        <div className="eyebrow">{T("Змінити значення")}</div>
        <Later />
      </>
    );
  }
  const row = rows.find((one) => `s:${one.block}` === chosen);
  if (row === undefined) return nothing;
  return (
    <>
      <div className="panelhead">
        <h3>{row.block}</h3>
        {close}
      </div>
      <div className="bname">{view.blocks.find((block) => block.id === row.block)?.name ?? ""}</div>
      <dl className="bfacts">
        <dt>{T("Збірка")}</dt>
        <dd>{row.assembly}</dd>
        {row.software !== null ? (
          <>
            <dt>{T("Програма")}</dt>
            <dd>{row.software}</dd>
          </>
        ) : null}
        <dt>{T("Каталог JLR")}</dt>
        <dd>{T(row.agrees ? "Збірка така, як каталог JLR має для цього блоку." : "Прочитане відрізняється від каталогу JLR.")}</dd>
        <dt>{T("У каталозі")}</dt>
        <dd>{T("{n} {w} цього блоку", { n: row.known, w: counts(row.known, "збірка", "збірки", "збірок") })}</dd>
        {row.later.length ? (
          <>
            <dt>{T("Новіші в каталозі")}</dt>
            <dd>{row.later.join(", ")}</dd>
          </>
        ) : null}
      </dl>
      <div className="eyebrow">{T("Оновити програму блоку")}</div>
      <Later />
    </>
  );
}

export function Configuration({ state, view, go, tab, onTab, chosen, onChoose, onOpen }: ConfigurationProps) {
  const checked = view !== null && state.stage >= 3;
  const { here } = state;
  useEffect(() => {
    if (checked && here) onOpen();
  }, [checked, here, onOpen]);
  if (view === null || state.stage < 3) {
    return (
      <>
        <Head page="configuration" go={go} />
        <Notice />
        <div className="panel">
          <Empty />
        </div>
      </>
    );
  }
  const groups = configOf(state.configuration);
  const parameters = groups.reduce((sum, group) => sum + group.rows.length, 0);
  const rows = softwareOf(state.passports, view.blocks.filter((block) => ANSWERED.has(block.state)));
  const agree = rows.filter((row) => row.agrees).length;
  const why = configWhy(state, view);
  const told = state.software === "done";
  // They are read while the car is in hand, and with it gone nothing is (2026-12-25).
  const progress = !here
    ? T("Програми блоків не прочитано.")
    : state.passports?.planned
      ? T("Читаю програми блоків: {i} з {n}", { i: state.passports.asked, n: state.passports.planned })
      : T("Читаю програми блоків.");
  return (
    <>
      <Head page="configuration" go={go} />
      <Notice />
      <div className="stats">
        <Stat
          label="Конфігурація"
          value={parameters || "—"}
          words={[
            parameters
              ? T("параметрів у {n} {where}", { n: groups.length, where: counts(groups.length, "групі", "групах", "групах") })
              : why.replace(/\.$/, "").toLowerCase(),
          ]}
        />
        <Stat
          label="Програми блоків"
          value={rows.length || "—"}
          words={[
            rows.length
              ? T("{a} як у каталозі JLR · {d} {w}", {
                  a: agree,
                  d: rows.length - agree,
                  w: counts(rows.length - agree, "відрізняється", "відрізняються", "відрізняються"),
                })
              : told
                ? T("у каталозі JLR записів немає")
                : T(here ? "читаю програми блоків" : "не прочитано"),
          ]}
        />
        <Stat label="Редагування конфігурації" value={T("у планах")} words={[T("у Pro")]} tone="muted word" />
        <Stat label="Програмування й заміна блоків" value={T("у планах")} words={[T("у Pro")]} tone="muted word" />
      </div>
      <div className="split rtsplit">
        <div className="panel">
          <div className="panelhead">
            <h3>{T(tab === "cfg" ? W("Конфігурація авто") : W("Програми блоків"))}</h3>
            <div className="seg" role="group" aria-label={T("Що показати")}>
              <button className="secondary" type="button" aria-pressed={tab === "cfg"} onClick={() => onTab("cfg")}>
                {T("Конфігурація")}
              </button>
              <button className="secondary" type="button" aria-pressed={tab === "sw"} onClick={() => onTab("sw")}>
                {T("Програми блоків")}
              </button>
            </div>
          </div>
          {tab === "cfg" ? (
            parameters ? (
              <ConfigTable groups={groups} chosen={chosen} onChoose={onChoose} />
            ) : (
              <Empty>{why}</Empty>
            )
          ) : rows.length ? (
            <SoftwareTable rows={rows} view={view} chosen={chosen} onChoose={onChoose} />
          ) : (
            <Empty>{told ? T("Для блоків цього авто в каталозі JLR записів немає.") : progress}</Empty>
          )}
        </div>
        <div className="panel pgpanel" aria-live="polite">
          <Details chosen={chosen} groups={groups} rows={rows} view={view} onChoose={onChoose} />
        </div>
      </div>
    </>
  );
}
