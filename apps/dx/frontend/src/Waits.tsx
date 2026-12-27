import { askOf } from "./asks";
import { EngineRows } from "./EngineField";
import { engineWords } from "./engines";
import type { EngineChoice } from "./Overview";
import { Head, type Go } from "./parts";
import { PAGES, type PageId } from "./pages";
import { LISTEN_SECONDS, type SessionState } from "./session";
import type { Step, StepId } from "./steps";
import { blockTitleOf, routeName, type View } from "./view";
import { T, W } from "./words";

/** From this second on the wait for a block is said. */
const WAIT_SAID = 5;
/** Why nothing goes on without the engine, and where a person finds it. */
const ENGINE_WHY = W("Авто не каже, який саме в нього двигун, а від цього залежить, як читати його блоки. Об’єм і пальне вказано в документах на авто.");

/** A step still ahead of the person. */
const AHEAD: Record<StepId, string> = {
  data: W("Введіть код доступу"),
  cable: W("Під’єднайте кабель"),
  ignition: W("Увімкніть запалювання"),
  engine: W("Виберіть двигун, якщо авто не назве його саме"),
  check: W("Дочекайтеся перевірки блоків"),
};

/** The same step once it is done; the check is done when the page is open. */
function doneWords(id: StepId, { model, named }: SessionState): string {
  if (id === "cable") return model === null ? T("Кабель під’єднано") : T("Цифрову модель під’єднано");
  if (id === "ignition") return T("Запалювання ввімкнено");
  return named?.engine == null ? T("Двигун відомий") : T("Двигун: {engine}", { engine: engineWords(named.engine) });
}

/** What the steps' own keys do. */
export interface Hands {
  onCode: () => void;
  onBringAgain: () => void;
  onAskAgain: () => void;
  /** The list of digital models, for a person with no cable at hand. */
  onModel: () => void;
  onIgnition: () => void;
}
interface Props extends Hands {
  steps: Step[];
  state: SessionState;
  view: View | null;
  engine: EngineChoice;
}

/** One step after another, each as it stands; the one that waits for the person has its own key. */
function Steps(props: Props) {
  const { steps, state } = props;
  return (
    <ol className="steplist">
      {steps.map((step, at) => (
        <li key={step.id} className={step.state} aria-current={step.state === "now" ? "step" : undefined}>
          <span className="stepmark" aria-hidden="true">
            {step.state === "done" ? "✓" : at + 1}
          </span>
          <div>{step.state === "now" ? <Now {...props} id={step.id} /> : <b>{step.state === "done" ? doneWords(step.id, state) : T(AHEAD[step.id])}</b>}</div>
        </li>
      ))}
    </ol>
  );
}

/** In the place of an open page the car has left: the ignition is off, or the check has begun anew. */
export function Closed({ page, go, ...rest }: Props & { page: PageId; go: Go }) {
  return (
    <>
      <Head page={page} go={go} />
      <div className="panel closed">
        <div className="panelhead">
          <h3>{T("Спершу зробіть це")}</h3>
        </div>
        <p className="muted">{T("Сторінка відкриється сама, щойно все буде готово.")}</p>
        <Steps {...rest} />
      </div>
    </>
  );
}

/**
 * The window that a press on a closed page opens over the page a person is on (2026-12-27): what is to be done first. It
 * follows what they do, and after the last step the page they pressed opens by itself.
 */
export function First({ page, onClose, ...rest }: Props & { page: PageId; onClose: () => void }) {
  const label = PAGES.find((one) => one.id === page)?.label ?? "";
  return (
    <>
      <h3 id="dlgtitle">{T("Спершу зробіть це")}</h3>
      <p id="dlgdesc">{T("Сторінка «{page}» відкриється сама, щойно все буде готово.", { page: T(label) })}</p>
      <Steps {...rest} />
      <div className="dialogbtns">
        <button className="secondary" type="button" onClick={onClose}>
          {T("Закрити")}
        </button>
      </div>
    </>
  );
}

/** The step that waits: what it is, how it is done, and the key that does it. */
function Now({ id, state, view, engine, onCode, onBringAgain, onAskAgain, onModel, onIgnition }: Props & { id: StepId }) {
  if (id === "check") {
    return (
      <>
        <b>{T("Зачекайте, іде перевірка блоків")}</b>
        {view === null ? null : <Progress state={state} view={view} />}
      </>
    );
  }
  if (id === "engine") {
    return (
      <>
        <b>{T("Виберіть двигун")}</b>
        <p>{T(ENGINE_WHY)}</p>
        {view === null ? null : (
          <div className="englist" role="group" aria-label={T("Оберіть двигун")}>
            <EngineRows named={view.named} choice={engine} />
          </div>
        )}
      </>
    );
  }
  const ask = askOf(state);
  const press = ask.key === null ? null : { bring: onBringAgain, ask: onAskAgain, ignition: onIgnition }[ask.key];
  // No cable at hand, or none in a car: everything can be looked at on the digital model.
  const model = id === "cable" && state.model === null;
  return (
    <>
      <b>{ask.title}</b>
      <p>{ask.words}</p>
      {model ? <p>{T("Немає кабелю під рукою? Подивіться все на цифровій моделі.")}</p> : null}
      {press !== null || ask.code || model ? (
        <div className="headbtns">
          {ask.code ? (
            <button className="primary" type="button" onClick={onCode}>
              {T("До коду доступу →")}
            </button>
          ) : null}
          {press !== null ? (
            <button className="primary" type="button" onClick={press}>
              {ask.key === "ignition" ? T("Увімкнути запалювання") : T("Спробувати ще раз")}
            </button>
          ) : null}
          {model ? (
            <button className="secondary" type="button" onClick={onModel}>
              {T("Під’єднати модель")}
            </button>
          ) : null}
        </div>
      ) : null}
    </>
  );
}

/** How far the check has come, and which block is asked now. */
export function Progress({ state, view }: { state: SessionState; view: View }) {
  const { doing } = state;
  if (doing === "engine") return <p className="progress">{T("Перевірка почнеться, щойно ви виберете двигун. Об’єм і пальне вказано в документах на авто.")}</p>;
  const waited = state.now === null ? 0 : Math.floor((performance.now() - state.now.since) / 1000);
  const now =
    view.now === null
      ? ""
      : T("Зараз: {block}", { block: view.now.id === view.now.name ? view.now.id : blockTitleOf(view.now) }) +
        (waited >= WAIT_SAID ? ` · ${T("чекаю відповіді {s} с", { s: waited })}` : "");
  const words =
    doing === "listening"
      ? T("Слухаю лінію {line}: {s} с", { line: view.quiet.map(routeName).join(", "), s: LISTEN_SECONDS })
      : doing === "mileage"
        ? T("Читаю пробіг по блоках")
        : doing === "battery"
          ? T("Читаю дані акумулятора")
          : doing === "blocks"
            ? T("Перевіряю блоки: {i} з {n}", { i: view.asked, n: view.known })
            : T("Читаю конфігурацію авто");
  return (
    <div
      className="progress"
      role="progressbar"
      aria-label={T("Перевірка блоків")}
      aria-valuemin={0}
      aria-valuemax={view.known}
      aria-valuenow={view.asked}
      aria-valuetext={T("{i} з {n}", { i: view.asked, n: view.known })}
    >
      {words}
      <div className="asking">{now}</div>
      <div className="bar">
        <i style={{ width: `${view.known ? Math.round((100 * view.asked) / view.known) : 0}%` }} />
      </div>
    </div>
  );
}
