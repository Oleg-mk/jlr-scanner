import { Fragment, useEffect, useMemo } from "react";
import { useAtRow } from "./atRow";
import type { KeptSession } from "./contracts.generated";
import { timesOf } from "./faultTimes";
import { Empty, FaultPill, Head, Sign, Stat, Views, type Go } from "./parts";
import { unitText } from "./sayings";
import type { FileState, SessionState } from "./session";
import {
  bareOf,
  CMP,
  compareSessions,
  everyCar,
  foundAmong,
  sessBlocks,
  sessionBefore,
  sessionsOf,
  sessResult,
  sessVolts,
  TRIED,
  type CompareRow,
  type KeptOf,
  type Sess,
  type Who,
} from "./sessionsView";
import { show } from "./show/show";
import { ourName, type View } from "./view";
import { counts, day, T, W, whole } from "./words";

export interface HistoryProps {
  state: SessionState;
  /** The car that has been checked; without one there are every car's sessions alone (Professional). */
  view: View | null;
  go: Go;
  /** Every car's sessions are open, and not this one's. */
  isEvery: boolean;
  onEvery: (isEvery: boolean) => void;
  /** What is looked for among them. */
  query: string;
  onQuery: (query: string) => void;
  /** One of them is looked at: the words of its codes are asked for. */
  onWhole: (kept: KeptSession) => void;
  /** A session's file from another computer is to be opened (Professional). */
  onFile: () => void;
  /** The session whose details are open, and whether it stands beside the one before it. */
  chosen: string | null;
  onChoose: (key: string | null) => void;
  comparing: boolean;
  onCompare: (on: boolean) => void;
  /** `who`: it is of another car than the one in hand, or of none in hand. */
  onReport: (session: Sess, by: HTMLElement, who?: Who) => void;
  onPro: (by: HTMLElement) => void;
}

/** One half of the page or the other, with the switch between them in the list's head; the page's own name and key are over both. */
type Half = Omit<HistoryProps, "isEvery" | "onEvery" | "onPro" | "query" | "onQuery" | "onWhole" | "onFile" | "go"> & { head: React.ReactNode; views: React.ReactNode };

const NOTICE_KEPT = W("Сесії зберігаються на цьому комп’ютері.");
const NOTICE_MODEL = W("Сесії цифрової моделі не зберігаються.");

/** What becomes of a chosen file, in the place of the details it would have. */
const FILE: Record<FileState, readonly [title: string, words: string]> = {
  reading: [W("Обрана сесія"), W("Читаю файл.")],
  NOT_A_SESSION: [
    W("Файл не відкрито"),
    W("Це не файл сесії ProwlOne, або він завантажився не повністю. Назва файлу сесії зазвичай починається з «prowlone-session»."),
  ],
  NO_CAR: [W("Файл не відкрито"), W("У цьому файлі немає жодного авто: в тій сесії нічого не прочитано.")],
  DIGITAL_MODEL: [W("Файл не відкрито"), W("У цьому файлі сесія цифрової моделі, а не справжнього авто.")],
  UNREADABLE: [W("Файл не відкрито"), W("Файл не вдалося прочитати. Скопіюйте його в папку «Завантаження» і спробуйте ще раз.")],
};

/** The date without its year, where the year stands beside it. */
const dayShort = (date: Date): string => day(date).replace(/ \d{4}$/, "");
const kmText = (km: number | null, unit: string): string => (km === null ? "—" : `${whole(km)}\u00a0${unitText(unit)}`);

function Tiles({ list, model, isPro }: { list: Sess[]; model: boolean; isPro: boolean }) {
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
    <div className={isPro ? "stats paired dated" : "stats"}>
      <Stat label="Сесій цього авто" value={list.length} words={[T(model ? "у цифровій моделі" : "на цьому комп’ютері")]} />
      <Stat label="Остання перевірка" value={day(current.date)} words={[T("ця сесія")]} tone="word" />
      <Stat label="Коди від минулої сесії" value={codesValue} words={[codesWords]} />
      <Stat label="Пробіг від минулої сесії" value={kmValue} words={[kmWords]} />
    </div>
  );
}

/** The same four places over every car's sessions; until they are read nothing is said of their number. */
function EveryTiles({ cars, isRead }: { cars: KeptOf[]; isRead: boolean }) {
  const unnamed = cars.filter(({ who }) => who.vin === null).length;
  const carried = cars.reduce((sum, { list }) => sum + list.filter((x) => x.isFromFile).length, 0);
  const coded = cars.filter(({ list }) => (list[0].faults ?? []).length > 0).length;
  const waits = [T("читаю сесії")];
  return (
    <div className="stats paired dated">
      <Stat label="Сесій" value={isRead ? cars.reduce((sum, { list }) => sum + list.length, 0) : "—"} words={isRead ? [carried > 0 ? T("з них із файлу: {n}", { n: carried }) : T("на цьому комп’ютері")] : waits} />
      <Stat
        label="Авто"
        value={isRead ? cars.length - unnamed : "—"}
        words={isRead ? [unnamed > 0 ? T("ще {n} без VIN", { n: unnamed }) : T("кожне за своїм VIN")] : waits}
      />
      <Stat
        label="Остання сесія"
        value={isRead && cars.length > 0 ? day(cars[0].list[0].date) : "—"}
        words={isRead ? cars.slice(0, 1).map(({ name, years }) => `${name} ${years}`) : waits}
        tone="word"
      />
      <Stat label="Авто з кодами" value={isRead ? coded : "—"} words={isRead ? [T("за останньою сесією кожного")] : waits} />
    </div>
  );
}

const Fact = ({ label, value }: { label: string; value: string }) => (
  <>
    <dt>{T(label)}</dt>
    <dd>{value}</dd>
  </>
);

/**
 * The chosen session: what was done, the blocks, what came of it, and its report. In every car's list it says whose it is
 * (`of`), and until the words of its codes have been read (`isBare`) its keys wait for them. What becomes of a file that is
 * being opened is said here too.
 */
function Details({
  list,
  of,
  isBare = false,
  hasNone = false,
  file,
  nameOf,
  chosen,
  onChoose,
  onCompare,
  onReport,
}: { list: Sess[]; of?: KeptOf; isBare?: boolean; hasNone?: boolean; file: FileState | null; nameOf: (block: string) => string } & Pick<
  HistoryProps,
  "chosen" | "onChoose" | "onCompare" | "onReport"
>) {
  const x = file === null ? list.find((one) => one.key === chosen) : undefined;
  if (x === undefined) {
    const [title, words] = file !== null ? FILE[file] : [W("Обрана сесія"), hasNone ? W("Тут будуть подробиці обраної сесії.") : W("Оберіть сесію в переліку: «Деталі».")];
    return (
      <>
        <div className="panelhead">
          <h3>{T(title)}</h3>
        </div>
        <div className="empty">{T(words)}</div>
      </>
    );
  }
  const tried = TRIED.flatMap(({ name, end }) => {
    const value = end(x);
    return value === null ? [] : [{ name, value }];
  });
  return (
    <>
      <div className="panelhead">
        <h3>{day(x.date)}</h3>
        <Sign className="pickclose" says={T("Зняти вибір сесії")} onClick={() => onChoose(null)}>
          ×
        </Sign>
      </div>
      {of === undefined ? null : <div className="bname">{`${of.name} · ${of.years}`}</div>}
      <dl className="bfacts">
        {of === undefined ? null : <Fact label="VIN" value={of.who.vin ?? "—"} />}
        <Fact label="Дата" value={day(x.date)} />
        <Fact label="Що зроблено" value={x.did.join(", ") || "—"} />
        <Fact label="Блоки" value={sessBlocks(x)} />
        <Fact label="Результат" value={sessResult(x)} />
        <Fact label="Пробіг" value={kmText(x.km, x.kmUnit)} />
        <Fact label="АКБ" value={sessVolts(x)} />
        {tried.map(({ name, value }) => (
          <Fact label={name} value={value} key={name} />
        ))}
      </dl>
      {x.faults !== null && x.faults.length > 0 ? (
        <>
          <div className="eyebrow">{T("Коди")}</div>
          {isBare ? (
            <p className="muted" role="status">
              {T("Читаю назви кодів.")}
            </p>
          ) : (
            <ul className="sscodes">
              {x.faults.map((fault, at) => (
                <li key={`${fault.block} ${fault.code} ${at}`} title={nameOf(fault.block) === "" ? undefined : `${fault.block} — ${nameOf(fault.block)}`}>
                  {`${fault.block} · ${fault.code} — ${fault.text}`}
                  {timesOf(fault).map((time) => (
                    <small key={time}>{time}</small>
                  ))}
                </li>
              ))}
            </ul>
          )}
        </>
      ) : null}
      <button className="primary" type="button" disabled={isBare} onClick={(event) => onReport(x, event.currentTarget, of?.who)}>
        {T("Відкрити звіт")}
      </button>
      {sessionBefore(list, x) !== null ? (
        <button className="secondary" type="button" disabled={isBare} onClick={() => onCompare(true)}>
          {T("Порівняти з попередньою")}
        </button>
      ) : null}
    </>
  );
}

const Plate = ({ state }: { state: CompareRow["was"] }) => (state === null ? <span className="muted">—</span> : <FaultPill state={state} />);

/** Two sessions side by side: every code of either and what became of it. */
function Comparison({ x, y, rows, nameOf }: { x: Sess; y: Sess; rows: CompareRow[]; nameOf: (block: string) => string }) {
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
                    <small>{nameOf(row.fault.block)}</small>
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
        <Sign className="pickclose" says={T("Повернутися до переліку сесій")} onClick={onBack}>
          ×
        </Sign>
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

/** What the two of them come to: the codes of either on three quarters, and what became of them on one. */
function SideBySide({ x, y, nameOf, onBack }: { x: Sess; y: Sess; nameOf: (block: string) => string; onBack: () => void }) {
  const rows = compareSessions(x, y);
  return (
    <div className="split rtsplit">
      <Comparison x={x} y={y} rows={rows} nameOf={nameOf} />
      <div className="panel sspanel" aria-live="polite">
        <ComparisonSide x={x} y={y} rows={rows} onBack={onBack} />
      </div>
    </div>
  );
}

const SessionRow = ({ x, chosen, onChoose }: { x: Sess } & Pick<HistoryProps, "chosen" | "onChoose">) => {
  const on = chosen === x.key;
  return (
    <tr className={on ? "sel" : undefined}>
      <td data-l={T("Дата")}>
        {day(x.date)}
        {x.current ? <span className="cur">{T("ця сесія")}</span> : null}
        {x.isFromFile ? <span className="cur">{T("з файлу")}</span> : null}
      </td>
      <td data-l={T("Що зроблено")}>{x.did.join(", ") || "—"}</td>
      <td data-l={T("Результат")}>{sessResult(x)}</td>
      <td className="num" data-l={T("Пробіг")}>
        {kmText(x.km, x.kmUnit)}
      </td>
      <td data-l="">
        <button className="secondary detbtn" type="button" aria-pressed={on} onClick={() => onChoose(on ? null : x.key)}>
          {T("Деталі")}
        </button>
      </td>
    </tr>
  );
};

/** The list, of one car's sessions or of every car's: the columns are the same in both. */
const Table = ({ children }: { children: React.ReactNode }) => (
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
    <tbody>{children}</tbody>
  </table>
);

/** Every car's list, which comes once its files are read: it stands then at the session that was opened meanwhile. */
const EveryList = ({ children }: { children: React.ReactNode }) => (
  <div className="tablewrap" ref={useAtRow("tr.sel")}>
    {children}
  </div>
);

/** What could not be read is said, and not taken for sessions there are none of (2026-12-22). */
const noticeOf = (words: string, hasFailed: boolean, unreadable: number, isCarried = false): string =>
  [
    T(words),
    isCarried ? T("Відкриті з файлу лишаються тут, доки програма відкрита.") : "",
    hasFailed ? T("Минулі сесії не вдалося прочитати з цього комп’ютера.") : "",
    unreadable > 0 ? T("Не вдалося прочитати файлів сесій: {n}.", { n: unreadable }) : "",
  ]
    .filter(Boolean)
    .join(" ");

/**
 * «Історія сесій»: this car's, and with Professional every car's beside them and those that come in a file (ADR-0049). The
 * key of the file is over both halves, so that the switch between them moves nothing.
 */
export function History({ isEvery, onEvery, query, onQuery, onWhole, onFile, onPro, view, go, ...rest }: HistoryProps) {
  const { isPro } = rest.state;
  const head = (
    <Head page="sessions" go={go}>
      {show() === null ? (
        <button className="secondary" type="button" onClick={(event) => (isPro ? onFile() : onPro(event.currentTarget))}>
          {T(isPro ? "Відкрити файл сесії" : "Відкрити файл сесії · PRO")}
        </button>
      ) : null}
    </Head>
  );
  const views = (
    <Views
      label={T("Чиї сесії")}
      views={[
        { id: "own", name: T("Це авто"), isClosed: view === null },
        { id: "every", name: T(isPro ? "Усі авто" : "Усі авто · PRO") },
      ]}
      open={isEvery ? "every" : "own"}
      onOpen={(half, by) => (half === "every" && !isPro ? onPro(by) : onEvery(half === "every"))}
    />
  );
  if (isEvery || view === null) return <Every {...rest} {...{ view, head, views, query, onQuery, onWhole }} />;
  return <Own {...rest} {...{ view, head, views }} />;
}

function Own({ state, view, head, views, chosen, onChoose, comparing, onCompare, onReport }: Half & { view: View }) {
  const list = useMemo(() => sessionsOf(state, view), [state, view]);
  const model = state.model !== null;
  const notice = noticeOf(model ? NOTICE_MODEL : NOTICE_KEPT, state.historyFailed, state.history?.unreadable ?? 0);
  const x = list.find((one) => one.key === chosen);
  const y = comparing && x !== undefined ? sessionBefore(list, x) : null;
  const nameOf = (id: string) => view.blocks.find((block) => block.id === id)?.name ?? "";
  return (
    <>
      {head}
      <Tiles list={list} model={model} isPro={state.isPro} />
      {x !== undefined && y !== null ? (
        <SideBySide x={x} y={y} nameOf={nameOf} onBack={() => onCompare(false)} />
      ) : (
        <>
          <div className="split rtsplit">
            <div className="panel">
              <div className="panelhead">
                <h3>{T("Сесії")}</h3>
                {views}
              </div>
              <div className="tablewrap">
                <Table>
                  {list.map((one) => (
                    <SessionRow x={one} chosen={chosen} onChoose={onChoose} key={one.key} />
                  ))}
                </Table>
                <div className="notice in">{notice}</div>
              </div>
            </div>
            <div className="panel sspanel" aria-live="polite">
              <Details list={list} file={state.file} nameOf={nameOf} chosen={chosen} onChoose={onChoose} onCompare={onCompare} onReport={onReport} />
            </div>
          </div>
          <div className="notice">{notice}</div>
        </>
      )}
    </>
  );
}

function Every({
  state,
  view,
  head,
  views,
  query,
  onQuery,
  onWhole,
  chosen,
  onChoose,
  comparing,
  onCompare,
  onReport,
}: Half & Pick<HistoryProps, "query" | "onQuery" | "onWhole">) {
  const { every } = state;
  const cars = useMemo(() => everyCar(state, view), [state, view]);
  const shown = foundAmong(cars, query);
  const of = cars.find(({ list }) => list.some((one) => one.key === chosen));
  const x = of?.list.find((one) => one.key === chosen);
  const before = of === undefined ? null : sessionBefore(of.list, x);
  const bare = useMemo(() => bareOf(state, [x, before]), [state, x, before]);
  useEffect(() => {
    for (const one of bare) onWhole(one);
  }, [bare, onWhole]);
  const hasFailed = every === "failed";
  const isCarried = cars.some(({ list }) => list.some((one) => one.isFromFile));
  const notice = noticeOf(NOTICE_KEPT, hasFailed, every === null || hasFailed ? 0 : every.unreadable, isCarried);
  const none =
    every === null
      ? T("Читаю сесії.")
      : cars.length === 0
        ? T(
            hasFailed
              ? "Минулі сесії не вдалося прочитати з цього комп’ютера."
              : "На цьому комп’ютері ще немає збережених сесій. Вони з’являться після перевірки авто, а сесію з іншого комп’ютера відкриє кнопка «Відкрити файл сесії».",
          )
        : shown.length === 0
          ? T("Нічого не знайдено.")
          : null;
  const nameOf = (id: string) => (of === undefined ? null : ourName(of.car, id)) ?? "";
  return (
    <>
      {head}
      <EveryTiles cars={cars} isRead={every !== null} />
      {comparing && of !== undefined && x !== undefined && before !== null ? (
        <SideBySide x={x} y={before} nameOf={nameOf} onBack={() => onCompare(false)} />
      ) : (
        <>
          <div className={cars.length === 0 ? "split rtsplit bare" : "split rtsplit"}>
            <div className="panel">
              <div className="panelhead">
                <h3>{T("Сесії")}</h3>
                <input
                  className="pickq ssq"
                  type="search"
                  value={query}
                  placeholder={T("Модель, рік, VIN або код")}
                  aria-label={T("Пошук у сесіях")}
                  onChange={(event) => onQuery(event.target.value)}
                />
                {views}
              </div>
              {none === null ? (
                <EveryList>
                  <Table>
                    {shown.map(({ name, years, car, who, list }) => (
                      <Fragment key={who.vin ?? car}>
                        <tr className="grp">
                          <th colSpan={5} scope="colgroup">
                            {[name, years, who.vin ?? T("VIN не прочитано"), `${list.length} ${counts(list.length, "сесія", "сесії", "сесій")}`].join(" · ")}
                          </th>
                        </tr>
                        {list.map((one) => (
                          <SessionRow x={one} chosen={chosen} onChoose={onChoose} key={one.key} />
                        ))}
                      </Fragment>
                    ))}
                  </Table>
                  <div className="notice in">{notice}</div>
                </EveryList>
              ) : (
                <Empty>{none}</Empty>
              )}
            </div>
            <div className="panel sspanel" aria-live="polite">
              <Details
                list={of?.list ?? []}
                of={of}
                isBare={bare.length > 0}
                hasNone={cars.length === 0}
                file={state.file}
                nameOf={nameOf}
                chosen={chosen}
                onChoose={onChoose}
                onCompare={onCompare}
                onReport={onReport}
              />
            </div>
          </div>
          <div className="notice">{notice}</div>
        </>
      )}
    </>
  );
}
