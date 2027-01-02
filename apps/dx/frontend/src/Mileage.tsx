import { Alarm } from "./Alarm";
import type { AlarmSwitch } from "./contracts.generated";
import { Crashes } from "./Crashes";
import { CLUSTER, mileageOf, type MileageRow, type MileageTable } from "./mileageTable";
import { MEMORIES, nameOfPlace, type Memory } from "./pages";
import { Empty, Head, Stat, Views, type Go } from "./parts";
import { unitText } from "./sayings";
import type { SessionState } from "./session";
import { Terrain } from "./Terrain";
import { routeName, type View } from "./view";
import { blocks as blocksWord, counts, fixed, T, whole } from "./words";

/** What the page shows: how far the car has gone by each of its blocks, or what one of them alone remembers. */
export type MileagePart = "mileage" | Memory;

export interface MileageProps {
  state: SessionState;
  view: View;
  go: Go;
  part: MileagePart;
  /** Each of the others has steps of its own before it, or this car has no such memory: its key says which. */
  isClosed: (part: Memory) => boolean;
  onPart: (part: MileagePart) => void;
  /** The block whose details are open. */
  chosen: string | null;
  onChoose: (block: string) => void;
  /** The crash that is looked at, where there were two. */
  crash: number | null;
  onCrash: (at: number) => void;
  /** The one that is open is asked for anew. */
  onRead: (part: Memory) => void;
  onReport: (opener: HTMLElement) => void;
  onLive: (sensor: AlarmSwitch) => void;
  /** From what one block counts to the mileage of them all. */
  onMileage: () => void;
}

const km = (value: number, of: string): string => `${whole(value)}\u00a0${unitText(of)}`;
/** The difference with its sign: «−131 072 км», «0». */
const signedKm = (diff: number, of: string): string => (diff === 0 ? "0" : `${diff > 0 ? "+" : "−"}${km(Math.abs(diff), of)}`);

function valueOf(row: MileageRow): string {
  if (row.kind === "declined") return T("немає такого числа");
  if (row.kind === "silent") return T("не відповів");
  if (row.km === null) return "—";
  return row.kind === "part" ? whole(row.km) : km(row.km, row.unit);
}

function noteOf(row: MileageRow): string {
  if (row.kind === "scale") return T("блок зберігає число в іншому масштабі — показано так, як його читають інші блоки");
  if (row.kind === "part") return T("зберігає лише частину числа — не порівнюється");
  if (row.kind === "turned") return T("байти стоять у зворотному порядку — прочитано так, як в інших блоках");
  if (row.kind === "apart") return row.twoWays ? T("можна прочитати двома способами — не порівнюється") : T("в інших одиницях — не порівнюється");
  return "";
}

/** The chosen block in a sentence, with the counts the core's notes carry. */
function sayOf(row: MileageRow, table: MileageTable): string {
  if (row.kind === "declined") return T("Блок відповів, що такого числа не має.");
  if (row.kind === "silent") return T("Блок не відповів — числа немає.");
  if (row.kind === "scale") {
    const n = table.rows.filter((one) => one !== row && one.kind === "num" && one.km === row.km).length;
    return T("Той самий запис, що в {n} {where}. За даними для цього блока вийшло б {own} — показано так, як читають інші.", {
      n,
      where: counts(n, "іншому блоці", "інших блоках", "інших блоках"),
      own: row.own === null ? "—" : `${fixed(row.own, 1)}\u00a0${unitText(row.unit)}`,
    });
  }
  if (row.kind === "part") {
    const n = table.agree;
    return T("Дорівнює молодшій частині числа, яке {verb} {n} {others}, — як у лічильника, що після {max} починає спочатку. Не порівнюється.", {
      verb: counts(n, "зберігає", "зберігають", "зберігають"),
      n,
      others: counts(n, "інший блок", "інші блоки", "інших блоків"),
      max: whole(65535),
    });
  }
  if (row.kind === "apart") {
    return row.twoWays
      ? T("Три байти цього числа можна прочитати двома способами, і жоден не збігається з іншими блоками. Не порівнюється.")
      : T("Цей блок рахує в інших одиницях, тому його число не порівнюється.");
  }
  let tail = "";
  if (row.diff !== null && Math.abs(row.diff) < 1e-9) {
    const n = table.agree - 1;
    tail =
      n > 0
        ? T("Таке саме число {verb} ще {n} {blocks}.", {
            verb: counts(n, "зберігає", "зберігають", "зберігають"),
            n,
            blocks: counts(n, "блок", "блоки", "блоків"),
          })
        : T("Інших чисел для порівняння немає.");
  } else if (row.diff !== null) tail = T("Від найбільшого числа відрізняється на {km}.", { km: km(Math.abs(row.diff), row.unit) });
  const turned = row.kind === "turned" ? `${T("Байти цього числа стоять у зворотному порядку: прочитано так, як читають інші блоки.")} ` : "";
  return (row.block.id === CLUSTER ? `${T("Це число показує панель приладів.")} ` : "") + turned + tail;
}

const Plate = () => <span className="state dash">{T("на панелі")}</span>;

const Notice = ({ inside }: { inside?: boolean }) => (
  <div className={inside ? "notice in" : "notice"}>
    {T(
      "Пробіг зберігає не лише панель приладів. Блоки розходяться і з чесних причин: замінена панель приладів, коробка чи блок подушок, поставлені після ремонту, несуть власний лічильник. Це показання, а не висновок.",
    )}
  </div>
);

function Tiles({ table }: { table: MileageTable }) {
  if (table.numbers.length === 0) {
    const why = T(table.rows.length === 0 && table.notRead ? "блоки поки не читаємо" : "жоден блок не повідомив пробіг");
    return (
      <>
        {["Пробіг", "На панелі приладів", "Збігаються", "Розходяться"].map((label) => (
          <Stat key={label} label={label} value="—" words={[why]} />
        ))}
      </>
    );
  }
  const cluster = table.rows.find((row) => row.block.id === CLUSTER);
  const part = table.numbers.length - table.compared.length;
  let shown = "—";
  let words = T("пробіг панелі приладів поки не читаємо");
  if (cluster?.compare && cluster.km !== null) {
    shown = km(cluster.km, cluster.unit);
    words = T("різниця з найбільшим: {d}", { d: signedKm(cluster.diff ?? 0, cluster.unit) });
  } else if (cluster?.kind === "part" && cluster.km !== null) {
    shown = whole(cluster.km);
    words = T("зберігає лише частину числа");
  } else if (cluster?.kind === "declined") words = T("панель приладів відповіла, що такого числа не має");
  else if (cluster !== undefined) words = T("панель приладів не відповіла");
  return (
    <>
      <Stat label="Пробіг" value={table.max === null ? "—" : km(table.max, table.unit)} words={[T("найбільше число серед блоків")]} />
      <Stat label="На панелі приладів" value={shown} words={[words]} />
      <Stat label="Збігаються" value={T("{a} з {n}", { a: table.agree, n: table.numbers.length })} words={[T("з найбільшим числом")]} />
      <Stat
        label="Розходяться"
        value={table.compared.length - table.agree}
        words={[
          part
            ? T("ще {n} {w}", { n: part, w: counts(part, "не порівнюється", "не порівнюються", "не порівнюються") })
            : T("з найбільшим числом"),
        ]}
      />
    </>
  );
}

/** What is not in the table: the blocks of a silent line, and those not read yet. */
function More({ table, view }: { table: MileageTable; view: View }) {
  const may = (n: number) => counts(n, "блок, який може", "блоки, які можуть", "блоків, які можуть");
  return (
    <>
      {table.quiet ? (
        <p className="mlmore">
          {T("Ще {n} {w} зберігати пробіг, — на лінії {line}, яка мовчить.", {
            n: table.quiet,
            w: may(table.quiet),
            line: view.quiet.map(routeName).join(", "),
          })}
        </p>
      ) : null}
      {table.notRead ? <p className="mlmore">{T("Ще {n} {w} зберігати пробіг, поки не читаємо.", { n: table.notRead, w: may(table.notRead) })}</p> : null}
    </>
  );
}

/** «Пам’ять авто»: what a car remembers of its past, each thing a view of the page («Так, будуємо», 2026-12-30, 2027-01-01 and 2027-01-02). */
export function Mileage(props: MileageProps) {
  const { part, isClosed, onPart } = props;
  const views = (
    <Views
      label={T("Що показати з минулого авто")}
      views={[
        { id: "mileage", name: T("Пробіг") },
        ...MEMORIES.map((id) => ({ id, name: nameOfPlace(id), isClosed: isClosed(id) })),
      ]}
      open={part}
      onOpen={onPart}
    />
  );
  if (part === "mileage") return <Distances {...props} views={views} />;
  const { state, view, go, crash, onCrash, onRead, onReport, onLive, onMileage } = props;
  const shared = { state, go, views, onBegin: () => onRead(part), onReport };
  if (part === "terrain") return <Terrain {...shared} view={view} onMileage={onMileage} />;
  return part === "alarm" ? <Alarm {...shared} onLive={onLive} /> : <Crashes {...shared} at={crash} onAt={onCrash} />;
}

function Distances({ state, view, go, chosen, onChoose, views }: MileageProps & { views: React.ReactNode }) {
  const table = mileageOf(view.blocks, state.mileage);
  if (table.rows.length === 0) {
    const may = counts(table.notRead, "блок, який може", "блоки, які можуть", "блоків, які можуть");
    return (
      <>
        <Head page="mileage" go={go} />
        <div className="stats paired">
          <Tiles table={table} />
        </div>
        <div className="split rtsplit">
          <div className="panel alone">
            <div className="panelhead">
              <h3>{T("Пробіг у кожному блоці")}</h3>
              {views}
            </div>
            <Empty>
              {table.notRead ? T("{n} {w} зберігати пробіг, поки не читаємо.", { n: table.notRead, w: may }) : T("Жоден блок не повідомив пробіг.")}
            </Empty>
          </div>
        </div>
        <Notice />
      </>
    );
  }
  const selected = table.rows.find((row) => row.block.id === chosen) ?? table.rows[0];
  return (
    <>
      <Head page="mileage" go={go} />
      <div className="stats paired">
        <Tiles table={table} />
      </div>
      <div className="split rtsplit">
        <div className="panel">
          <div className="panelhead">
            <h3>{T("Пробіг у кожному блоці")}</h3>
            <span className="muted" style={{ fontSize: 12 }}>
              {blocksWord(table.rows.length)}
            </span>
            {views}
          </div>
          <div className="tablewrap">
            <table className="data stack mltable">
              <thead>
                <tr>
                  <th>{T("Блок")}</th>
                  <th>{T("Пробіг")}</th>
                  <th>{T("Різниця з найбільшим")}</th>
                  <th>
                    <span className="sr">{T("Деталі")}</span>
                  </th>
                </tr>
              </thead>
              <tbody>
                {table.rows.map((row) => {
                  const on = row === selected;
                  const note = noteOf(row);
                  return (
                    <tr key={row.block.id} className={[on ? "sel" : "", row.km === null ? "none" : ""].filter(Boolean).join(" ") || undefined}>
                      <td data-l={T("Блок")}>
                        {row.block.id}
                        {row.block.id === CLUSTER ? <Plate /> : null}
                        <small>{row.block.name}</small>
                        {note ? <small>{note}</small> : null}
                      </td>
                      <td className="num" data-l={T("Пробіг")}>
                        {valueOf(row)}
                      </td>
                      <td className="num" data-l={T("Різниця")}>
                        {row.compare && row.diff !== null ? signedKm(row.diff, row.unit) : "—"}
                      </td>
                      <td data-l="">
                        <button className="secondary detbtn" type="button" aria-pressed={on} onClick={() => onChoose(row.block.id)}>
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
          <More table={table} view={view} />
        </div>
        <div className="panel mlpanel" aria-live="polite">
          <div className="panelhead">
            <h3>{selected.block.id}</h3>
            {selected.block.id === CLUSTER ? <Plate /> : null}
          </div>
          <div className="bname">{selected.block.name}</div>
          <dl className="bfacts">
            <dt>{T("Пробіг")}</dt>
            <dd>{valueOf(selected)}</dd>
            <dt>{T("Різниця з найбільшим")}</dt>
            <dd>{selected.compare && selected.diff !== null ? signedKm(selected.diff, selected.unit) : "—"}</dd>
          </dl>
          <p className="mlsay">{sayOf(selected, table)}</p>
        </div>
      </div>
      <Notice />
    </>
  );
}
