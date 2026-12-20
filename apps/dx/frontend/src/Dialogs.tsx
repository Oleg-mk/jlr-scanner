import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { engineInNumber, engineShort } from "./engines";
import { faultWord, gatewaysOf, noCodesIn, remain, unitText, voltsText } from "./sayings";
import type { CarSession, SessionState } from "./session";
import { ModelPlate } from "./TopBar";
import { ANSWERED, blockTitleOf, faultsOf, routeName, SILENT, type Block, type Fault, type View } from "./view";
import { codes, counts, day, inBlocks, T, W, whole } from "./words";

/** The window that is open over the page. */
export type Dialog =
  | { kind: "clear"; blocks: string[]; chosen: boolean }
  | { kind: "behind"; line: string }
  | { kind: "report" }
  | { kind: "pro" };

interface Props {
  dialog: Dialog;
  session: CarSession;
  state: SessionState;
  view: View | null;
  onClose: () => void;
  onReport: () => void;
}

/** A window over the page: what is in it takes the keys until it closes. */
export function DialogWindow(props: Props) {
  const { dialog, onClose } = props;
  const box = useRef<HTMLDivElement>(null);
  const [busy, setBusy] = useState(false);
  useLayoutEffect(() => {
    const first = box.current?.querySelector<HTMLElement>(dialog.kind === "pro" ? ".dialogbtns .primary" : ".dialogbtns .secondary");
    first?.focus({ preventScroll: true });
    if (box.current) box.current.scrollTop = 0;
  }, [dialog]);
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
        {dialog.kind === "clear" ? <Clear {...props} {...dialog} onBusy={setBusy} /> : null}
        {dialog.kind === "behind" ? <Behind {...props} line={dialog.line} /> : null}
        {dialog.kind === "report" ? <Report {...props} /> : null}
        {dialog.kind === "pro" ? <Pro onClose={onClose} /> : null}
      </div>
    </div>
  );
}

/** Clear the codes: what is asked of which blocks, then what came of it. */
function Clear({
  session,
  state,
  view,
  blocks,
  chosen,
  onBusy,
  onClose,
  onReport,
}: Props & { blocks: string[]; chosen: boolean; onBusy: (busy: boolean) => void }) {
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
      const results = await session.clear(blocks);
      const cleared = results.filter((result) => result.state === "CLEARED");
      const kept = results.filter((result) => result.state !== "CLEARED").map((result) => result.ecuFamily);
      const left = cleared.reduce((count, result) => count + (result.codesAfter?.length ?? 0), 0);
      setDone(clearedWords(cleared.map((result) => result.ecuFamily), left, kept));
    } catch {
      setDone(T("Стерти коди не вдалося. Перевірте, чи ввімкнено запалювання, і спробуйте ще раз."));
    } finally {
      setWorking(false);
      onBusy(false);
    }
  };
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

function clearedWords(cleared: string[], left: number, kept: string[]): string {
  const refused = kept.length ? T("Не стерто: {list}.", { list: kept.join(", ") }) : "";
  if (cleared.length === 0) return refused || T("Стерти коди не вдалося. Перевірте, чи ввімкнено запалювання, і спробуйте ще раз.");
  const one = cleared.length === 1;
  return [
    one
      ? T("Коди стерто, блок {id} прочитано знову.", { id: cleared[0] })
      : T("Коди стерто, блоки прочитано знову ({n}).", { n: cleared.length }),
    left > 0
      ? T("Активні несправності повертаються одразу: {left} {codes}.", { left: remain(left), codes: codes(left) })
      : T(one ? "У цьому блоці кодів не лишилося." : "У цих блоках кодів не лишилося."),
    refused,
  ]
    .filter(Boolean)
    .join(" ");
}

/** Read the blocks behind a gateway: what the gateway is told, block by block, and that nothing is written. */
function Behind({ session, view, line, onClose }: Props & { line: string }) {
  const blocks = (view?.blocks ?? []).filter((block) => block.line === line && block.gateway !== null);
  const gateway = gatewaysOf(blocks);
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
            void session.readBehindGateway(line);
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
          <td>{fault.text}</td>
        </tr>
      ))}
    </tbody>
  </table>
);

/**
 * What the check came to: what was asked, what came back, and what was done
 * after it. The codes are those the check found, not what is left of them:
 * that is what a person takes to a mechanic.
 */
function Report({ state, view, onClose }: Props) {
  if (view === null) return null;
  const { car, year, vin, decoded } = view.named;
  const engine = engineInNumber(decoded);
  const { blocks } = view;
  const ids = (fits: (block: Block) => boolean) => blocks.filter(fits).map((block) => block.id);
  const answered = blocks.filter((block) => ANSWERED.has(block.state)).length;
  const silent = ids((block) => SILENT.has(block.state));
  const found = [
    ...view.faults.filter((fault) => !state.cleared.has(fault.block)),
    ...[...state.cleared].flatMap(([block, one]) => faultsOf(block, one.found)),
  ];
  const left = view.faults.filter((fault) => state.cleared.has(fault.block));
  const lists: Array<[text: string, list: string[]]> = [
    [W("Не відповіли: {list}."), silent],
    [W("Не вдалося прочитати: {list}."), ids((block) => block.state === "fail")],
    [W("Шлюз не бачить: {list}."), ids((block) => block.state === "unseen")],
    [W("Поки не читаємо: {list}."), ids((block) => block.state === "notread")],
    [W("За шлюзом, не прочитано: {list}."), ids((block) => block.state === "gate")],
  ];
  const asked = [
    `${answered} ${counts(answered, "відповів", "відповіли", "відповіли")}`,
    `${silent.length} ${counts(silent.length, "не відповів", "не відповіли", "не відповіли")}`,
    ...view.quiet.map((route) => T("мовчить {line}", { line: routeName(route) })),
  ].join(" · ");
  const behind = blocks.filter((block) => block.viaGateway);
  return (
    <>
      <div className="report">
        <h3 id="dlgtitle">
          {T("Звіт сесії")} · {day(state.readAt ?? new Date())}
        </h3>
        {state.model ? (
          <p className="plate">
            <ModelPlate state={state} />
          </p>
        ) : null}
        <p id="dlgdesc">
          {`${car.make} ${car.model}${engine ? ` ${engineShort(engine)}` : ""} · ${year} · ${car.programme}`}
          <br />
          VIN: {vin ?? "—"}
        </p>
        <h4>{T("Що опитано")}</h4>
        <p>{asked}</p>
        {lists.map(([text, list]) =>
          list.length ? (
            <p className="muted" key={text}>
              {T(text, { list: list.join(", ") })}
            </p>
          ) : null,
        )}
        <h4>{T("Що отримано")}</h4>
        {found.length ? <CodeTable faults={found} /> : <p>{answered ? noCodesIn(answered, blocks.length) : "—"}</p>}
        <dl className="bfacts">
          <dt>{T("Пробіг")}</dt>
          <dd>
            {view.mileage === null
              ? "—"
              : `${whole(view.mileage.value)} ${unitText(view.mileage.unit)} · ${T("однаковий у {n} {where}", {
                  n: view.mileage.same,
                  where: inBlocks(view.mileage.same),
                })}`}
          </dd>
          <dt>{T("АКБ")}</dt>
          <dd>{voltsText(state.checkVolts ?? state.volts.at(-1))}</dd>
        </dl>
        {state.cleared.size || behind.length ? <h4>{T("Що зроблено")}</h4> : null}
        {state.cleared.size ? (
          <>
            <p>{T("Стерто коди: {list}.", { list: [...state.cleared.keys()].join(", ") })}</p>
            {left.length ? (
              <>
                <p>{T("Після повторного читання:")}</p>
                <CodeTable faults={left} />
              </>
            ) : (
              <p>{T("Після повторного читання кодів не лишилося.")}</p>
            )}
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
      </div>
      {state.model ? <p className="modelnote">{T("Звіт цифрової моделі не зберігається.")}</p> : null}
      <div className="dialogbtns">
        <button className="secondary" type="button" onClick={onClose}>
          {T("Закрити")}
        </button>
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
