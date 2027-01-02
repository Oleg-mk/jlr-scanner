import { Fragment, useEffect, useState } from "react";
import { Head, Paper, Reading } from "./Buying";
import { buyingOf } from "./buyingView";
import { isGoing } from "./course";
import { timesOf } from "./faultTimes";
import { SaveFile } from "./parts";
import { outcomeOf } from "./routinesView";
import { faultWord, gatewaysOf, noCodesIn, unitText } from "./sayings";
import type { CarSession, SessionState } from "./session";
import { currentSession, isOfClear, sessBlocks, sessVolts, TRIED, whoOf, type Figures, type Sess, type Who } from "./sessionsView";
import { ModelPlate } from "./TopBar";
import { ANSWERED, type Block, type Fault, type View } from "./view";
import { day, inBlocks, T, W, whole } from "./words";

/** A session by the hour it is told of. */
interface Stood {
  state: SessionState;
  view: View;
}

interface Props {
  session: CarSession;
  /** As it stood when the window was opened: another car put on the cable changes nothing in it (2026-12-25). */
  opened: Stood;
  /** As it stands now, and that may be with another car. */
  live: { state: SessionState; view: View | null };
  /** One the history holds; without it, the one under way. */
  chosen?: Sess;
  /** It opens at the paper before buying: the window about Pro gives place to it again. */
  isAtBuying?: boolean;
  onPro: () => void;
  onClose: () => void;
}

/**
 * How far the reading for the paper before buying has come; `ELSEWHERE`: the car on the cable is not the one that was checked;
 * `LOCKED`: it is of Professional (the owner, 2026-12-31), and nothing is asked of the car for it. On a digital model it is open
 * to everybody: there one sees what it is.
 */
type Stage = "LOCKED" | "AWAY" | "ELSEWHERE" | "READING" | "FAILED" | "TOLD";
function stageOf({ past, connected, supply, here, stage, isPro, model }: SessionState, goesOn: boolean): Stage {
  if (!isPro && model === null) return "LOCKED";
  if (past !== null && past !== "failed" && !isGoing(past)) return "TOLD";
  if (goesOn && connected && here && stage === 3) return past === "failed" ? "FAILED" : "READING";
  return goesOn && (!connected || supply === "none") ? "AWAY" : "ELSEWHERE";
}

/** The paper goes to the printer, or into a file that is called what it is. */
function print(name: string): void {
  const was = document.title;
  const putBack = () => {
    document.title = was;
  };
  window.addEventListener("afterprint", putBack, { once: true });
  document.title = name;
  window.print();
}

/**
 * The two papers a car's check comes to, in one window whose head and keys stand while the paper is read: what the check found,
 * for a mechanic, and what the car's past tells, for one who is about to buy it (the owner, 2026-12-31; ADR-0062). The file for
 * us is the session's under way: not an earlier one's, nor this one's once another car has begun its own.
 */
export function Report({ session, opened, live, chosen, isAtBuying = false, onPro, onClose }: Props) {
  const [isBuying, setBuying] = useState(isAtBuying);
  const goesOn = live.state.named === opened.state.named;
  // What the car tells while the window is open goes into the paper before buying; what another car tells does not.
  const [last, setLast] = useState<Stood>(opened);
  if (goesOn && live.view !== null && live.state !== last.state) setLast({ state: live.state, view: live.view });
  const { model } = opened.state;
  const x = chosen ?? currentSession(opened.state, opened.view);
  const stage = stageOf(last.state, goesOn);
  const isWanted = isBuying && stage === "READING";
  useEffect(() => {
    if (isWanted) void session.readPast();
  }, [isWanted, session]);
  const who = whoOf(opened.view.named);
  return (
    <>
      <div className="paperhead panelhead">
        <h3 id="dlgtitle">{T("Звіт")}</h3>
        {x.current ? (
          <div className="seg" role="group" aria-label={T("Який звіт")}>
            <button type="button" aria-pressed={!isBuying} onClick={() => setBuying(false)}>
              {T("Звіт перевірки")}
            </button>
            <button type="button" aria-pressed={isBuying} onClick={() => setBuying(true)}>
              {T("Перед купівлею")}
            </button>
          </div>
        ) : null}
      </div>
      <div className="paperbody" key={String(isBuying)}>
        {isBuying ? (
          <BeforeBuying {...last} stage={stage} onAgain={() => void session.readPast()} onPro={onPro} />
        ) : (
          <Checked x={x} who={who} above={<Model state={opened.state} />} blocks={x.current ? opened.view.blocks : []} runs={x.current ? opened.state.done : []} />
        )}
      </div>
      <div className="dialogbtns">
        {model === null ? null : <p className="modelnote">{T("Звіт цифрової моделі не зберігається.")}</p>}
        <button className="secondary" type="button" onClick={onClose}>
          {T("Закрити")}
        </button>
        {model === null && x.current && goesOn ? (
          <SaveFile save={(label, withCrash) => session.saveFile(label, withCrash)} hasCrash={last.state.isCrashKept} />
        ) : null}
        {model === null && !(isBuying && stage === "LOCKED") ? (
          <button
            className="primary"
            type="button"
            disabled={isBuying && stage !== "TOLD"}
            onClick={() => print(`${isBuying ? T("Перевірка перед купівлею") : T("Звіт перевірки")}, ${who.called}, ${day(x.date)}`)}
          >
            {T("Друк / зберегти PDF")}
          </button>
        ) : null}
      </div>
    </>
  );
}

/** The report of another car's session, out of every car's list (Professional): the paper of its check, and nothing asked of a car. */
export const KeptReport = ({ x, who, onClose }: { x: Sess; who: Who; onClose: () => void }) => (
  <>
    <div className="paperhead panelhead">
      <h3 id="dlgtitle">{T("Звіт")}</h3>
    </div>
    <div className="paperbody">
      <Checked x={x} who={who} />
    </div>
    <div className="dialogbtns">
      <button className="secondary" type="button" onClick={onClose}>
        {T("Закрити")}
      </button>
      <button className="primary" type="button" onClick={() => print(`${T("Звіт перевірки")}, ${who.called}, ${day(x.date)}`)}>
        {T("Друк / зберегти PDF")}
      </button>
    </div>
  </>
);

const Model = ({ state: { model } }: { state: SessionState }) =>
  model === null ? null : (
    <p className="plate">
      <ModelPlate model={model} />
    </p>
  );

/** The paper before buying, or what it waits for: no half of it is shown. */
function BeforeBuying({ state, view, stage, onAgain, onPro }: Stood & { stage: Stage; onAgain: () => void; onPro: () => void }) {
  if (stage === "TOLD") {
    return (
      <Paper state={state} view={view} above={<Model state={state} />} />
    );
  }
  return (
    <>
      <div className="buy">
        <Model state={state} />
        <Head state={state} view={view} its={buyingOf(state, view)} />
      </div>
      {stage === "LOCKED" ? (
        <div className="notice">
          <p>{T("Цей звіт — у Pro. Він каже, про що спитати продавця, що без зауважень і що сталося з авто за пробігом. На цифровій моделі його бачать усі.")}</p>
          <button className="primary" type="button" onClick={onPro}>
            {T("Перейти на Pro")}
          </button>
        </div>
      ) : null}
      {stage === "READING" ? <Reading state={state} /> : null}
      {stage === "FAILED" ? (
        <div className="notice" role="status">
          <p>{T("Пам’ять блоків прочитати не вдалося. Перевірте, чи кабель щільно в роз’ємі й чи ввімкнено запалювання.")}</p>
          <button className="secondary" type="button" onClick={onAgain}>
            {T("Повторити")}
          </button>
        </div>
      ) : null}
      {stage === "AWAY" ? (
        <div className="notice" role="status">
          <p>{T("Для цього звіту DX ще має прочитати пам’ять блоків. Під’єднайте кабель до авто й увімкніть запалювання: читання почнеться саме.")}</p>
        </div>
      ) : null}
      {stage === "ELSEWHERE" ? (
        <div className="notice" role="status">
          <p>{T("Для цього звіту DX ще має прочитати пам’ять блоків, а авто на кабелі не впізнане як перевірене. Закрийте звіт і перевірте авто ще раз.")}</p>
        </div>
      ) : null}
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

/** What a block had learned, number by number: the one who judges of the gearbox, or of the engine, goes by these. */
const FiguresTable = ({ head, lines, isSaid = false }: Figures) => (
  <table className={isSaid ? "data said" : "data"}>
    <thead>
      <tr>
        {head.map((words) => (
          <th key={words}>{words}</th>
        ))}
      </tr>
    </thead>
    <tbody>
      {lines.map((row) => (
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
 * mechanic.
 */
function Checked({
  x,
  who,
  above = null,
  blocks = [],
  runs = [],
}: {
  x: Sess;
  who: Who;
  above?: React.ReactNode;
  /** What only the session under way has: its blocks as they stand, and what they ran. */
  blocks?: readonly Block[];
  runs?: SessionState["done"];
}) {
  const failed = blocks.filter((block) => block.state === "fail").map((block) => block.id);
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
  // Read again after the clear, or not: only a read says what is there now (2026-12-22). Of an earlier session that is not kept.
  const isSeen = (block: string) => x.current && (x.heard?.has(block) ?? false);
  const [silentSeen, silentUnseen] = [x.unanswered.filter(isSeen), x.unanswered.filter((block) => !isSeen(block))];
  const readAgain = [...(x.cleared === null ? [] : [...x.cleared].filter((block) => block !== "*" && !x.unreadAfterClear.includes(block))), ...silentSeen];
  const left = x.current ? (x.faults ?? []).filter((fault) => readAgain.includes(fault.block)) : [];
  // Blocks that gave their codes, apart from those that refused them (2026-12-22).
  const gave = x.heard === null ? (x.answered ?? 0) : x.heard.size;
  const nothing =
    gave > 0
      ? noCodesIn(gave, all) + (x.refused.length ? ` ${T("Відмовили дати коди: {n}.", { n: x.refused.length })}` : "")
      : x.refused.length
        ? T("Жоден блок не дав своїх кодів: відмовили {n}.", { n: x.refused.length })
        : "—";
  const behind = blocks.filter((block) => block.viaGateway);
  // What an earlier session did beyond the check, where nothing more of it is kept.
  const more = x.current
    ? x.did.filter((one) => one === T("поточні дані"))
    : x.did.slice(1).filter((one) => !TRIED.some(({ did }) => T(did) === one) && !isOfClear(one, x));
  const tried = TRIED.flatMap(({ name, end, figures }) => {
    const said = end(x);
    return said === null ? [] : [{ name, said, figures: figures?.(x) }];
  });
  const done = x.cleared !== null || x.unanswered.length > 0 || behind.length > 0 || more.length > 0 || runs.length > 0 || tried.length > 0;
  return (
    <div className="report sheet">
      <h3>
        {T("Звіт сесії")} · {day(x.date)}
      </h3>
      {above}
      <p id="dlgdesc">
        {who.line}
        <br />
        VIN: {who.vin ?? "—"}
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
        <p>
          {every
            ? T("Стерто коди в усіх блоках, що відповіли.")
            : T("Стерто коди: {list}.", { list: [...x.cleared].join(", ") })}
        </p>
      ) : null}
      {silentSeen.length ? <p>{T("Без відповіді на стирання: {list}.", { list: silentSeen.join(", ") })}</p> : null}
      {silentUnseen.length ? (
        <p>{T("Без відповіді на стирання: {list}. Чи стерто там коди, невідомо.", { list: silentUnseen.join(", ") })}</p>
      ) : null}
      {x.current ? (
        left.length ? (
          <>
            <p>{T("Після повторного читання:")}</p>
            <CodeTable faults={left} />
          </>
        ) : readAgain.length ? (
          <p>
            {x.unreadAfterClear.length || silentUnseen.length
              ? T("Після повторного читання кодів не лишилося: {list}.", { list: readAgain.join(", ") })
              : T("Після повторного читання кодів не лишилося.")}
          </p>
        ) : null
      ) : null}
      {x.current && x.unreadAfterClear.length ? (
        <p>{T("Після стирання не прочитано знову: {list}. Що там зараз, невідомо.", { list: x.unreadAfterClear.join(", ") })}</p>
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
      {tried.map(({ name, said, figures }) => (
        <Fragment key={name}>
          <p>{`${T(name)}: ${said}.`}</p>
          {figures === undefined ? null : <FiguresTable {...figures} />}
        </Fragment>
      ))}
      {x.writtenBy !== null ? <p className="muted">{T("Версія програми: {n}.", { n: x.writtenBy })}</p> : null}
    </div>
  );
}
