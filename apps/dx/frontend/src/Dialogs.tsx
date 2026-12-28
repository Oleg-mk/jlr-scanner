import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { KIND, outcomeOf, stepSentences, type Proc } from "./routinesView";
import type { Car } from "./cars";
import type { KeptGearbox } from "./contracts.generated";
import { modelWithEngine } from "./engines";
import type { EngineChoice } from "./Overview";
import type { PageId } from "./pages";
import { timesOf } from "./faultTimes";
import { SaveFile } from "./parts";
import { endOfGearbox, figuresOf } from "./gearboxView";
import { endOfMisfire } from "./misfireView";
import { faultWord, gatewaysOf, noCodesIn, remain, unitText } from "./sayings";
import type { Basis, CarSession, NotDone, SessionState } from "./session";
import { stepsTo } from "./steps";
import { ModelPlate } from "./TopBar";
import { currentSession, sessBlocks, sessVolts, type Sess } from "./sessionsView";
import { endOfTrial } from "./stopStartView";
import { ANSWERED, blockTitleOf, faultsOf, type Fault, type View } from "./view";
import { First, type Hands } from "./Waits";
import { codes, day, inBlocks, T, W, whole } from "./words";

/** The window that is open over the page. */
/** A confirmation names the run it was opened on (the re-audit of 2026-12-22, finding 02). */
export type Dialog =
  /** A page was pressed that has nothing to show yet: what is to be done first (2026-12-27). */
  | { kind: "first"; page: PageId }
  | { kind: "clear"; blocks: string[]; chosen: boolean; basis: Basis }
  | { kind: "behind"; line: string; basis: Basis }
  /** The document of a session as it stood when it was opened: another car put on the cable changes nothing in it (2026-12-25). */
  | { kind: "report"; state: SessionState; view: View; session?: Sess }
  | { kind: "routine"; proc: Proc; name: string; basis: Basis }
  /** A digital model was pressed while the car on the cable is being checked, or was read (2026-12-28). */
  | { kind: "model"; car: Car }
  | { kind: "pro" };

interface Props {
  dialog: Dialog;
  session: CarSession;
  state: SessionState;
  view: View | null;
  /** The keys of the steps to a page that is still closed. */
  hands: Hands & { engine: EngineChoice };
  onClose: () => void;
  onReport: () => void;
}

/** What takes the focus when a window opens: the step that waits, the main key of the plan, else the key that only closes. */
const FIRST_KEY: Partial<Record<Dialog["kind"], string>> = { first: ".steplist button", pro: ".dialogbtns .primary" };

/** A window over the page: what is in it takes the keys until it closes. */
export function DialogWindow(props: Props) {
  const { dialog, onClose } = props;
  const box = useRef<HTMLDivElement>(null);
  const [busy, setBusy] = useState(false);
  // The step that waits now: when it is done, the next one's key takes the focus.
  const steps = dialog.kind === "first" ? (stepsTo(dialog.page, props.state) ?? []) : [];
  const turn = steps.find((step) => step.state === "now")?.id;
  useLayoutEffect(() => {
    const own = FIRST_KEY[dialog.kind];
    const first = (own === undefined ? null : box.current?.querySelector<HTMLElement>(own)) ?? box.current?.querySelector<HTMLElement>(".dialogbtns .secondary");
    first?.focus({ preventScroll: true });
    if (box.current) box.current.scrollTop = 0;
  }, [dialog, turn]);
  useEffect(() => {
    const keys = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        if (!busy) onClose();
        return;
      }
      if (event.key !== "Tab" || box.current === null) return;
      const stops = [...box.current.querySelectorAll<HTMLElement>("button")].filter((stop) => !stop.hasAttribute("disabled"));
      const [first, last] = [stops[0], stops.at(-1)];
      if (first === undefined || last === undefined) return;
      const at = document.activeElement;
      if (!box.current.contains(at)) {
        event.preventDefault();
        first.focus();
      } else if (event.shiftKey && at === first) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && at === last) {
        event.preventDefault();
        first.focus();
      }
    };
    document.addEventListener("keydown", keys);
    return () => document.removeEventListener("keydown", keys);
  }, [busy, onClose]);
  return (
    <div className="overlay open">
      <div className="dialog" role="dialog" aria-modal="true" aria-labelledby="dlgtitle" aria-describedby="dlgdesc" ref={box}>
        {dialog.kind === "first" ? (
          <First {...props.hands} page={dialog.page} steps={steps} state={props.state} view={props.view} onClose={onClose} />
        ) : null}
        {dialog.kind === "clear" ? <Clear {...props} {...dialog} onBusy={setBusy} /> : null}
        {dialog.kind === "behind" ? <Behind {...props} line={dialog.line} basis={dialog.basis} /> : null}
        {dialog.kind === "report" ? (
          <Report {...props} state={dialog.state} view={dialog.view} chosen={dialog.session} goesOn={props.state.named === dialog.state.named} />
        ) : null}
        {dialog.kind === "routine" ? <Routine {...props} proc={dialog.proc} name={dialog.name} basis={dialog.basis} onBusy={setBusy} /> : null}
        {dialog.kind === "model" ? <FromCar {...props} car={dialog.car} /> : null}
        {dialog.kind === "pro" ? <Pro onClose={onClose} /> : null}
      </div>
    </div>
  );
}

/** From the car on the cable to a digital model: what becomes of the car's check, before it is ended. */
function FromCar({ session, state, car, onClose }: Props & { car: Car }) {
  return (
    <>
      <h3 id="dlgtitle">{T("Перейти на цифрову модель?")}</h3>
      <p id="dlgdesc">
        {state.stage === 2
          ? T("Перевірка вашого авто зупиниться і почнеться спочатку, щойно ви від’єднаєте модель.")
          : T("Прочитане з вашого авто закриється, а ця сесія лишиться в його історії. Щойно ви від’єднаєте модель, авто на кабелі перевіриться знову.")}
      </p>
      <div className="dialogbtns">
        <button className="secondary" type="button" onClick={onClose}>
          {T("Скасувати")}
        </button>
        <button
          className="primary"
          type="button"
          onClick={() => {
            onClose();
            void session.connectModel(car);
          }}
        >
          {T("Перейти")}
        </button>
      </div>
    </>
  );
}

/** Clear the codes: what is asked of which blocks, then what came of it. */
function Clear({
  session,
  state,
  view,
  blocks,
  chosen,
  basis,
  onBusy,
  onClose,
  onReport,
}: Props & { blocks: string[]; chosen: boolean; basis: Basis; onBusy: (busy: boolean) => void }) {
  const [done, setDone] = useState<string | null>(null);
  const [working, setWorking] = useState(false);
  const name = (id: string) => {
    const block = view?.blocks.find((one) => one.id === id);
    return block ? blockTitleOf(block) : id;
  };
  if (done !== null) {
    return (
      <>
        <h3 id="dlgtitle">{T("Готово")}</h3>
        <p id="dlgdesc">{done}</p>
        <div className="dialogbtns">
          <button className="secondary" type="button" onClick={onReport}>
            {T("Звіт перевірки")}
          </button>
          <button className="primary" type="button" onClick={onClose}>
            {T("Закрити")}
          </button>
        </div>
      </>
    );
  }
  const clear = async () => {
    setWorking(true);
    onBusy(true);
    try {
      const results = await session.clear(blocks, basis);
      if (typeof results === "string") return setDone(notDoneWords(results, "clear"));
      const cleared = results.filter((result) => result.state === "CLEARED");
      // No answer came to these: whether they cleared is not known, and they are neither cleared nor kept (2026-12-22).
      const unanswered = results.filter((result) => result.state === "UNKNOWN");
      // Refused, or not asked any more once the car had left the cable (2026-12-25).
      const kept = blocks.filter((id) => ![...cleared, ...unanswered].some((result) => result.ecuFamily === id));
      const left = cleared.reduce((count, result) => count + (result.codesAfter?.length ?? 0), 0);
      // Not read again: what such a block holds now is not known, and it is said so.
      const unread = cleared.filter((result) => result.codesAfter === null).map((result) => result.ecuFamily);
      const again = cleared.filter((result) => result.codesAfter !== null).map((result) => result.ecuFamily);
      const silentRead = unanswered.filter((result) => result.codesAfter !== null).map((result) => result.ecuFamily);
      const silentUnread = unanswered.filter((result) => result.codesAfter === null).map((result) => result.ecuFamily);
      setDone(clearedWords(again, left, kept, unread, silentRead, silentUnread));
    } catch {
      setDone(T("Стерти коди не вдалося. Перевірте, чи ввімкнено запалювання, і спробуйте ще раз."));
    } finally {
      setWorking(false);
      onBusy(false);
    }
  };
  // The car this window was opened for left the cable meanwhile: there is nothing to confirm (2026-12-22).
  if (!working && !session.holds(basis)) return <Gone title={T("Стерти коди несправностей")} onClose={onClose} />;
  return (
    <>
      <h3 id="dlgtitle">{T("Стерти коди несправностей")}</h3>
      <p>{T(chosen ? "Вибрані блоки ({n}):" : "Блоки, у яких знайдено коди ({n}):", { n: blocks.length })}</p>
      <p className="blocklist">
        {blocks.map((id) => (
          <span key={id} style={{ display: "block" }}>
            {name(id)}
          </span>
        ))}
      </p>
      <p id="dlgdesc">
        {T("ProwlOne DX попросить ці блоки стерти збережені коди і відразу прочитає їх знову. Якщо несправність справжня, код повернеться — зараз або згодом.")}
      </p>
      <p className="muted">{T("Дія виконується на ваш власний ризик.")}</p>
      <div className="dialogbtns">
        {working ? (
          <span role="status">{T("Стираю коди: {block}…", { block: state.clearing ?? blocks[0] })}</span>
        ) : null}
        <button className="secondary" type="button" disabled={working} onClick={onClose}>
          {T("Скасувати")}
        </button>
        <button className="primary" type="button" disabled={working} onClick={() => void clear()}>
          {T("Стерти")}
        </button>
      </div>
    </>
  );
}

/**
 * Run a self test or a reset: one confirmation, as for the clear of codes, with what SDD does before it said;
 * then what it came to, and what SDD does after it. The person at the car does those steps.
 */
function Routine({
  session,
  state,
  view,
  proc,
  name,
  basis,
  onBusy,
  onClose,
}: Props & { proc: Proc; name: string; basis: Basis; onBusy: (busy: boolean) => void }) {
  const [result, setResult] = useState<{ done: boolean; text: string } | null>(null);
  const [found, setFound] = useState<Fault[]>([]);
  const [working, setWorking] = useState(false);
  const block = view?.blocks.find((one) => one.id === proc.block);
  const before = stepSentences(proc.plan?.before ?? []);
  const after = stepSentences(proc.plan?.after ?? [], (proc.plan?.before ?? []).includes("GEAR_PARK"));
  if (result !== null) {
    return (
      <>
        <h3 id="dlgtitle">{T(result.done ? "Готово" : "Не виконано")}</h3>
        <p id="dlgdesc">{result.text}</p>
        {found.length ? (
          <ul className="sscodes">
            {found.map((fault) => (
              <li key={fault.code}>{`${fault.code} — ${fault.text}`}</li>
            ))}
          </ul>
        ) : null}
        {result.done && after.length ? (
          <>
            <p>{T("Після процедури:")}</p>
            <ol className="steps">
              {after.map((line, at) => (
                <li key={at}>{line}</li>
              ))}
            </ol>
          </>
        ) : null}
        <div className="dialogbtns">
          <button className="primary" type="button" onClick={onClose}>
            {T("Закрити")}
          </button>
        </div>
      </>
    );
  }
  const run = async () => {
    setWorking(true);
    onBusy(true);
    try {
      const seen = await session.runRoutine(proc, basis);
      if (typeof seen === "string") setResult({ done: false, text: notDoneWords(seen, "routine") });
      else if (seen === null) setResult({ done: false, text: T("Запустити процедуру не вдалося. Перевірте, чи ввімкнено запалювання, і спробуйте ще раз.") });
      else {
        setFound(faultsOf(proc.block, seen.codesFound));
        setResult(outcomeOf(proc, seen));
      }
    } catch {
      setResult({ done: false, text: T("Запустити процедуру не вдалося. Перевірте, чи ввімкнено запалювання, і спробуйте ще раз.") });
    } finally {
      setWorking(false);
      onBusy(false);
    }
  };
  if (!working && !session.holds(basis)) return <Gone title={T("Запустити процедуру")} onClose={onClose} />;
  return (
    <>
      <h3 id="dlgtitle">{T("Запустити процедуру")}</h3>
      <p className="blocklist">
        {`${proc.block} — ${block?.name ?? ""}`}
        <br />
        {name}
      </p>
      <p id="dlgdesc">
        {T(KIND[proc.kind].what)}
        {proc.seconds ? ` ${T("Триває {s}.", { s: `${proc.seconds} ${T("с")}` })}` : ""}
      </p>
      {before.length ? (
        <>
          <p>{T("Перед запуском:")}</p>
          <ol className="steps">
            {before.map((line, at) => (
              <li key={at}>{line}</li>
            ))}
          </ol>
        </>
      ) : null}
      <p className="muted">{T("Дія виконується на ваш власний ризик.")}</p>
      <div className="dialogbtns">
        {working ? <span role="status">{T("Виконується…")}</span> : null}
        {working ? (
          <button className="secondary" type="button" disabled={state.routineRun?.state !== "RUNNING"} onClick={() => void session.stopRoutine()}>
            {T("Зупинити")}
          </button>
        ) : (
          <button className="secondary" type="button" onClick={onClose}>
            {T("Скасувати")}
          </button>
        )}
        <button className="primary" type="button" disabled={working} onClick={() => void run()}>
          {T("Запустити")}
        </button>
      </div>
    </>
  );
}

/** A confirmation of a car that left the cable: what it was for, said, and nothing to confirm (2026-12-22). */
function Gone({ title, onClose }: { title: string; onClose: () => void }) {
  return (
    <>
      <h3 id="dlgtitle">{title}</h3>
      <p id="dlgdesc">{T("Поки це вікно було відкрите, кабель виймали з авто: нічого не зроблено. Закрийте вікно й підтвердьте знову.")}</p>
      <div className="dialogbtns">
        <button className="secondary" type="button" onClick={onClose}>
          {T("Закрити")}
        </button>
      </div>
    </>
  );
}

/** Why a confirmed operation did nothing, in words. */
function notDoneWords(why: NotDone, what: "clear" | "routine"): string {
  if (why === "another car") return T("Поки це вікно було відкрите, кабель виймали з авто: нічого не зроблено. Закрийте вікно й підтвердьте знову.");
  return what === "clear"
    ? T("Кабель під’єднали до авто знову після читання: щоб стерти коди, прочитайте їх знову.")
    : T("Кабель під’єднали до авто знову після читання: щоб запустити процедуру, прочитайте коди блока знову.");
}

function clearedWords(
  cleared: string[],
  left: number,
  kept: string[],
  unread: string[] = [],
  silentRead: string[] = [],
  silentUnread: string[] = [],
): string {
  const refused = kept.length ? T("Не стерто: {list}.", { list: kept.join(", ") }) : "";
  const unknown = unread.length ? T("Коди стерто в {list}, але прочитати знову не вдалося: що там тепер, невідомо.", { list: unread.join(", ") }) : "";
  const silent = [
    silentRead.length
      ? T("Без відповіді на стирання: {list}. Чи стерто, невідомо; блоки прочитано знову, і що в них зараз, видно серед несправностей.", {
          list: silentRead.join(", "),
        })
      : "",
    silentUnread.length
      ? T("Без відповіді на стирання, і прочитати знову не вдалося: {list}. Чи стерто, невідомо.", { list: silentUnread.join(", ") })
      : "",
  ]
    .filter(Boolean)
    .join(" ");
  if (cleared.length === 0)
    return [unknown, silent, refused].filter(Boolean).join(" ") || T("Стерти коди не вдалося. Перевірте, чи ввімкнено запалювання, і спробуйте ще раз.");
  const one = cleared.length === 1;
  return [
    one
      ? T("Коди стерто, блок {id} прочитано знову.", { id: cleared[0] })
      : T("Коди стерто, блоки прочитано знову ({n}).", { n: cleared.length }),
    left > 0
      ? T("Активні несправності повертаються одразу: {left} {codes}.", { left: remain(left), codes: codes(left) })
      : T(one ? "У цьому блоці кодів не лишилося." : "У цих блоках кодів не лишилося."),
    unknown,
    silent,
    refused,
  ]
    .filter(Boolean)
    .join(" ");
}

/** Read the blocks behind a gateway: what the gateway is told, block by block, and that nothing is written. */
function Behind({ session, view, line, basis, onClose }: Props & { line: string; basis: Basis }) {
  const blocks = (view?.blocks ?? []).filter((block) => block.line === line && block.gateway !== null);
  const gateway = gatewaysOf(blocks);
  if (!session.holds(basis)) return <Gone title={T("Прочитати блоки за {gateway}", { gateway })} onClose={onClose} />;
  return (
    <>
      <h3 id="dlgtitle">{T("Прочитати блоки за {gateway}", { gateway })}</h3>
      <p className="blocklist">
        {blocks.map((block) => (
          <span key={block.id} style={{ display: "block" }}>
            {blockTitleOf(block)}
          </span>
        ))}
      </p>
      <p id="dlgdesc">
        {T("Спершу {gateway} каже, які блоки бачить у своїй мережі: решту не питаємо.", { gateway })}{" "}
        {T("{gateway} отримує команду передавати запити одному блоку, читаються номер деталі й коди несправностей цього блоку, і {gateway} отримує команду припинити. Потім наступний блок.", { gateway })}
      </p>
      <p>{T("У жоден блок нічого не записується, жоден код не стирається.")}</p>
      <p className="muted">{T("Авто стоїть, запалювання увімкнене, двигун вимкнений.")}</p>
      <div className="dialogbtns">
        <button className="secondary" type="button" onClick={onClose}>
          {T("Скасувати")}
        </button>
        <button
          className="primary"
          type="button"
          onClick={() => {
            onClose();
            void session.readBehindGateway(line, basis);
          }}
        >
          {T("Прочитати блоків: {n}", { n: blocks.length })}
        </button>
      </div>
    </>
  );
}

const CodeTable = ({ faults }: { faults: Fault[] }) => (
  <table className="data">
    <thead>
      <tr>
        <th>{T("Блок")}</th>
        <th>{T("Код")}</th>
        <th>{T("Стан")}</th>
        <th>{T("Опис")}</th>
      </tr>
    </thead>
    <tbody>
      {faults.map((fault, at) => (
        <tr key={`${fault.block} ${fault.code} ${at}`}>
          <td>{fault.block}</td>
          <td>{fault.code}</td>
          <td>{faultWord(fault.state)}</td>
          <td>
            {fault.text}
            {timesOf(fault).map((time) => (
              <small key={time}>{time}</small>
            ))}
          </td>
        </tr>
      ))}
    </tbody>
  </table>
);

/** What the gearbox's block had learned of every clutch: the one who judges of the gearbox goes by these. */
const GearboxTable = ({ kept }: { kept: KeptGearbox | null }) => (
  <table className="data">
    <thead>
      <tr>
        <th>{T("Фрикціон")}</th>
        <th>{T("Час наповнення")}</th>
        <th>{T("Тиск наповнення")}</th>
      </tr>
    </thead>
    <tbody>
      {figuresOf(kept).map((row) => (
        <tr key={row[0]}>
          {row.map((words, at) => (
            <td key={at}>{words}</td>
          ))}
        </tr>
      ))}
    </tbody>
  </table>
);

/**
 * What a session's check came to: what was asked, what came back, and what was
 * done after it - this session's, or one the history holds. The codes are those
 * the check found, not what is left of them: that is what a person takes to a
 * mechanic. The file for us is the session's under way: not an earlier one's,
 * nor this one's once another car has begun its own (`goesOn`).
 */
function Report({ session, state, view, onClose, chosen, goesOn }: Props & { chosen?: Sess; goesOn: boolean }) {
  if (view === null) return null;
  const { car, year, vin } = view.named;
  const x = chosen ?? currentSession(state, view);
  const { blocks } = view;
  const failed = x.current ? blocks.filter((block) => block.state === "fail").map((block) => block.id) : [];
  const lists: Array<[text: string, list: string[]]> = [
    [W("Не відповіли: {list}."), x.mute],
    [W("Не вдалося прочитати: {list}."), failed],
    [W("Шлюз не бачить: {list}."), x.unseen],
    [W("Поки не читаємо: {list}."), x.unread],
    [W("За шлюзом, не прочитано: {list}."), x.gateLeft],
  ];
  const found = x.found ?? [];
  const all = x.answered === null ? 0 : x.answered + x.silent + x.notRead + x.gate + x.unseen.length;
  const every = x.cleared?.has("*") ?? false;
  // Read again after the clear, or not: only a read says what is there now (2026-12-22).
  const readAgain = x.cleared === null ? [] : [...x.cleared].filter((block) => block !== "*" && !x.unreadAfterClear.includes(block));
  const left = x.current && x.cleared !== null ? (x.faults ?? []).filter((fault) => readAgain.includes(fault.block)) : [];
  // Blocks that gave their codes, apart from those that refused them (2026-12-22).
  const gave = x.heard === null ? (x.answered ?? 0) : x.heard.size;
  const nothing =
    gave > 0
      ? noCodesIn(gave, all) + (x.refused.length ? ` ${T("Відмовили дати коди: {n}.", { n: x.refused.length })}` : "")
      : x.refused.length
        ? T("Жоден блок не дав своїх кодів: відмовили {n}.", { n: x.refused.length })
        : "—";
  const behind = x.current ? blocks.filter((block) => block.viaGateway) : [];
  // What an earlier session did beyond the check, where nothing more of it is kept.
  const more = x.current
    ? x.did.filter((one) => one === T("поточні дані"))
    : x.did
        .slice(1)
        .filter((one) => ![T("стоп-старт"), T("пропуски запалювання"), T("коробка передач")].includes(one) && (x.cleared === null || !one.startsWith(T("стерто коди").slice(0, 6))));
  const trial = endOfTrial(x.stopStart);
  const misfires = endOfMisfire(x.misfire);
  const gearbox = endOfGearbox(x.gearbox);
  const runs = x.current ? state.done : [];
  const done = x.cleared !== null || behind.length > 0 || more.length > 0 || runs.length > 0 || trial !== null || misfires !== null || gearbox !== null;
  return (
    <>
      <div className="report">
        <h3 id="dlgtitle">
          {T("Звіт сесії")} · {day(x.date)}
        </h3>
        {state.model ? (
          <p className="plate">
            <ModelPlate model={state.model} />
          </p>
        ) : null}
        <p id="dlgdesc">
          {`${car.make} ${modelWithEngine(view.named)} · ${year} · ${car.programme}`}
          <br />
          VIN: {vin ?? "—"}
        </p>
        <h4>{T("Що опитано")}</h4>
        <p>{sessBlocks(x)}</p>
        {lists.map(([text, list]) =>
          list.length ? (
            <p className="muted" key={text}>
              {T(text, { list: list.join(", ") })}
            </p>
          ) : null,
        )}
        <h4>{T("Що отримано")}</h4>
        {found.length ? <CodeTable faults={found} /> : <p>{nothing}</p>}
        {x.mayBeGateway.length ? (
          <p className="muted">
            {T("Коди {list} могли прийти від самого шлюзу: номер деталі блока не вдалося відрізнити від шлюзового.", {
              list: x.mayBeGateway.join(", "),
            })}
          </p>
        ) : null}
        <dl className="bfacts">
          <dt>{T("Пробіг")}</dt>
          <dd>
            {x.km === null
              ? "—"
              : `${whole(x.km)} ${unitText(x.kmUnit)}${
                  x.same ? ` · ${T("однаковий у {n} {where}", { n: x.same, where: inBlocks(x.same) })}` : ""
                }`}
          </dd>
          <dt>{T("АКБ")}</dt>
          <dd>{sessVolts(x)}</dd>
        </dl>
        {done ? <h4>{T("Що зроблено")}</h4> : null}
        {x.cleared !== null ? (
          <>
            <p>
              {every
                ? T("Стерто коди в усіх блоках, що відповіли.")
                : T("Стерто коди: {list}.", { list: [...x.cleared].join(", ") })}
            </p>
            {x.current ? (
              left.length ? (
                <>
                  <p>{T("Після повторного читання:")}</p>
                  <CodeTable faults={left} />
                </>
              ) : readAgain.length ? (
                <p>
                  {x.unreadAfterClear.length
                    ? T("Після повторного читання кодів не лишилося: {list}.", { list: readAgain.join(", ") })
                    : T("Після повторного читання кодів не лишилося.")}
                </p>
              ) : null
            ) : null}
            {x.current && x.unreadAfterClear.length ? (
              <p>{T("Після стирання не прочитано знову: {list}. Що там зараз, невідомо.", { list: x.unreadAfterClear.join(", ") })}</p>
            ) : null}
          </>
        ) : null}
        {behind.length ? (
          <p>
            {T("Прочитано блоки за {gateway}: відповіли {answered} з {asked}.", {
              gateway: gatewaysOf(behind),
              answered: behind.filter((block) => ANSWERED.has(block.state)).length,
              asked: behind.length,
            })}
          </p>
        ) : null}
        {runs.map((one, at) => (
          <p key={`run-${at}`}>{`${T(one.name)} · ${one.block}: ${outcomeOf(one, one.run).text}`}</p>
        ))}
        {more.map((one) => (
          <p key={one}>{`${one.charAt(0).toUpperCase()}${one.slice(1)}.`}</p>
        ))}
        {trial === null ? null : <p>{`${T("Стоп-старт")}: ${trial}.`}</p>}
        {misfires === null ? null : <p>{`${T("Пропуски запалювання")}: ${misfires}.`}</p>}
        {gearbox === null ? null : (
          <>
            <p>{`${T("Коробка передач")}: ${gearbox}.`}</p>
            <GearboxTable kept={x.gearbox} />
          </>
        )}
        {x.writtenBy !== null ? <p className="muted">{T("Версія програми: {n}.", { n: x.writtenBy })}</p> : null}
      </div>
      {state.model ? <p className="modelnote">{T("Звіт цифрової моделі не зберігається.")}</p> : null}
      <div className="dialogbtns">
        <button className="secondary" type="button" onClick={onClose}>
          {T("Закрити")}
        </button>
        {state.model === null && x.current && goesOn ? <SaveFile save={(label) => session.saveFile(label)} /> : null}
        {state.model ? null : (
          <button className="primary" type="button" onClick={() => window.print()}>
            {T("Друк / зберегти")}
          </button>
        )}
      </div>
    </>
  );
}

/** The owner's split of 2026-12-07; the way on comes later. */
const EDITIONS: ReadonlyArray<readonly [what: string, free: string, pro: string]> = [
  [W("Ідентифікація автомобіля"), "✓", "✓"],
  [W("Повна перевірка всіх блоків"), "✓", "✓"],
  [W("Читання та стирання кодів несправностей"), "✓", "✓"],
  [W("Поточні параметри"), "✓", "✓"],
  [W("Паспорт блоку"), "✓", "✓"],
  [W("Читання конфігурації"), "✓", "✓"],
  [W("Базовий звіт"), "✓", "✓"],
  [W("Порівняння з минулою сесією"), "✓", "✓"],
  [W("Пробіг по блоках"), "✓", "✓"],
  [W("Акумулятор"), "✓", "✓"],
  [W("Сервісні процедури"), W("базові"), W("повні")],
  [W("Розширений аналіз сигналів"), "—", "✓"],
  [W("Порівняння конфігурації із заводською"), "—", "✓"],
  [W("Редагування конфігурації"), "—", "✓"],
  [W("Програмування блоків"), "—", "✓"],
  [W("Професійна історія автомобілів"), "—", "✓"],
];

function Pro({ onClose }: { onClose: () => void }) {
  const [asked, setAsked] = useState(false);
  return (
    <>
      <h3 id="dlgtitle">{T("Що дає перехід на Pro")}</h3>
      <p id="dlgdesc">{T("ProwlOne DX Professional — для професійної роботи.")}</p>
      <div className="tablewrap">
        <table className="data protable">
          <thead>
            <tr>
              <th>{T("Можливість")}</th>
              <th>Free</th>
              <th>Pro</th>
            </tr>
          </thead>
          <tbody>
            {EDITIONS.map(([what, free, pro]) => (
              <tr key={what}>
                <td>{T(what)}</td>
                <td className={free === "—" ? "mark muted" : "mark"}>{T(free)}</td>
                <td className="mark pro">{T(pro)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {asked ? <p className="muted">{T("Сторінку підписки чи оплати ще не вирішено.")}</p> : null}
      <div className="dialogbtns">
        <button className="secondary" type="button" onClick={onClose}>
          {T("Закрити")}
        </button>
        <button className="primary" type="button" onClick={() => setAsked(true)}>
          {T("Перейти на Pro")}
        </button>
      </div>
    </>
  );
}
