import { Fragment } from "react";
import {
  ageText,
  BATTERY_GROUPS,
  batteryOf,
  daysWord,
  DRAIN_MA,
  FULL_COUNT,
  GRADE_WORDS,
  RULE,
  YEARS,
  type BatteryView,
  type Grade,
} from "./batteryView";
import { Empty, Head, Stat, type Go } from "./parts";
import type { SessionState } from "./session";
import type { View } from "./view";
import { T, W } from "./words";

export interface BatteryProps {
  state: SessionState;
  view: View | null;
  go: Go;
  /** The value whose details are open. */
  chosen: string | null;
  onChoose: (id: string) => void;
}

const TONE: Record<Grade, string> = { good: "green", warn: "amber", bad: "red" };

const GradePlate = ({ grade }: { grade: Grade }) => <span className={`state ${grade}`}>{T(GRADE_WORDS[grade][0])}</span>;

/** Why a value the page names is not there. */
const whyNot = (battery: BatteryView): string =>
  T(
    battery.unfitted
      ? W("датчика акумулятора немає")
      : !battery.has
        ? W("авто його не рахує")
        : battery.unread
          ? W("блок поки не читаємо")
          : battery.withheld
            ? W("блок не дав цих даних")
            : W("блок не відповів"),
  );

/** Why the page has no more than the voltage, or nothing where it has more. */
function lackOf(battery: BatteryView): string | null {
  if (battery.unfitted) {
    return T("У цьому авто немає датчика акумулятора: так записано в його конфігурації. Тому заряд, витік і вік авто не рахує.");
  }
  if (battery.unread) return T("Блок, який веде дані про акумулятор, поки не читаємо.");
  if (battery.silent) return T("Блок, який веде дані про акумулятор, не відповів.");
  if (battery.withheld) return T("Блок, який веде дані про акумулятор, не дав цих даних.");
  return battery.has ? null : T("Блоки цього авто не ведуть даних про акумулятор.");
}

function noticeOf(battery: BatteryView): string {
  const lack = lackOf(battery);
  if (lack === null) {
    return T(
      "Оцінка спирається на заряд, витік і вік, які рахує саме авто. Скільки ємності батарея вже втратила, авто не міряє: це показує перевірка під навантаженням.",
    );
  }
  return `${lack} ${battery.measured ? T("Напругу міряє кабель.") : T("Кабель не виміряв напруги.")}`;
}

function Tiles({ battery }: { battery: BatteryView }) {
  const by = (id: string) => battery.rows.find((row) => row.id === id);
  const charge = by("4028");
  const drain = by("4025");
  const age = by("4027");
  const why = whyNot(battery);
  const says: string[] = [];
  if (charge?.grade === "bad") says.push(T("заряд {n} %, спершу зарядіть", { n: charge.n ?? 0 }));
  if (charge?.grade === "warn") says.push(T("заряд {n} %, варто зарядити", { n: charge.n ?? 0 }));
  if (drain?.grade === "warn") says.push(T("витік {n} мА, добре до {m}", { n: drain.n ?? 0, m: DRAIN_MA }));
  if (age?.grade === "warn") says.push(T("понад {n} років у роботі", { n: YEARS }));
  const fine = [charge && T("заряд"), drain && T("витік"), age && T("вік")].filter(Boolean).join(", ");
  const { grade, type, stand } = battery;
  const dayAverage = drain?.name === T("Витік за добу");
  return (
    <>
      <Stat
        label="Оцінка"
        value={grade === null ? "—" : T(GRADE_WORDS[grade][1])}
        words={[
          grade === null
            ? battery.has
              ? whyNot(battery)
              : T("даних для оцінки немає")
            : says.length
              ? says.join("; ")
              : T("у нормі: {list}", { list: fine }),
        ]}
        tone={grade === null ? undefined : TONE[grade]}
      />
      <Stat
        label="Заряд"
        value={charge?.value ?? "—"}
        words={[
          charge === undefined
            ? why
            : type !== null
              ? T("близько {a} з {n} А·год", { a: Math.round((type.ah * (charge.n ?? 0)) / 100), n: type.ah })
              : T("за розрахунком авто"),
        ]}
      />
      <Stat
        label="Витік на стоянці"
        value={drain?.value ?? "—"}
        words={[
          drain === undefined
            ? why
            : stand !== null
              ? T("до половини заряду — {d}", { d: daysWord(stand) })
              : charge?.grade === "bad"
                ? T("заряду на стоянку немає")
                : T(dayAverage ? "середній за добу" : "коли авто спить"),
        ]}
      />
      <Stat
        label="Вік"
        value={age?.n == null ? "—" : ageText(age.n)}
        words={[age === undefined ? why : T("{d} у роботі", { d: age.value })]}
      />
    </>
  );
}

export function Battery({ state, view, go, chosen, onChoose }: BatteryProps) {
  if (view === null || state.stage < 3) {
    return (
      <>
        <Head page="battery" go={go} />
        <div className="panel">
          <Empty />
        </div>
      </>
    );
  }
  const battery = batteryOf(view.blocks, state.order, state.battery, state.batteryVolts ?? state.checkVolts);
  const selected = battery.rows.find((row) => row.id === chosen) ?? battery.rows[0];
  const notice = noticeOf(battery);
  return (
    <>
      <Head page="battery" go={go} />
      <div className="stats">
        <Tiles battery={battery} />
      </div>
      <div className="split rtsplit">
        <div className="panel">
          <div className="panelhead">
            <h3>{T("Дані про акумулятор")}</h3>
          </div>
          <div className="tablewrap">
            <table className="data stack bttable">
              <thead>
                <tr>
                  <th>{T("Показник")}</th>
                  <th>{T("Значення")}</th>
                  <th>{T("Оцінка")}</th>
                  <th>
                    <span className="sr">{T("Деталі")}</span>
                  </th>
                </tr>
              </thead>
              <tbody>
                {BATTERY_GROUPS.map(([group, word]) => {
                  const rows = battery.rows.filter((row) => row.group === group);
                  if (rows.length === 0) return null;
                  return (
                    <Fragment key={group}>
                      <tr className="grp">
                        <th colSpan={4} scope="colgroup">
                          {T(word)}
                        </th>
                      </tr>
                      {rows.map((row) => (
                        <tr key={row.id} className={row === selected ? "sel" : undefined}>
                          <td data-l={T("Показник")}>
                            {row.name}
                            <small>{row.block ?? T("кабель")}</small>
                          </td>
                          <td className="num" data-l={T("Значення")}>
                            {row.value}
                          </td>
                          <td className="grade" data-l={T("Оцінка")}>
                            {row.grade !== null ? <GradePlate grade={row.grade} /> : null}
                          </td>
                          <td data-l="">
                            <button className="secondary detbtn" type="button" aria-pressed={row === selected} onClick={() => onChoose(row.id)}>
                              {T("Деталі")}
                            </button>
                          </td>
                        </tr>
                      ))}
                    </Fragment>
                  );
                })}
              </tbody>
            </table>
            <div className="notice in">{notice}</div>
          </div>
        </div>
        <div className="panel mlpanel btpanel" aria-live="polite">
          <div className="panelhead">
            <h3>{selected.name}</h3>
            {selected.grade !== null ? <GradePlate grade={selected.grade} /> : null}
          </div>
          <dl className="bfacts">
            <dt>{T("Значення")}</dt>
            <dd>{selected.value}</dd>
            <dt>{T("Звідки")}</dt>
            <dd>{selected.block ?? T("кабель")}</dd>
          </dl>
          <p className="mlsay">{selected.what}</p>
          {selected.id === "4027" && selected.n === FULL_COUNT ? (
            <p className="mlmore">{T("{d}: схоже, це межа лічильника. Насправді днів може бути більше.", { d: selected.value })}</p>
          ) : null}
          {RULE[selected.id] ? <p className="mlmore">{T(RULE[selected.id])}</p> : null}
        </div>
      </div>
      <div className="notice">{notice}</div>
    </>
  );
}
