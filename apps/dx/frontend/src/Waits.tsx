import { askOf } from "./asks";
import { EngineRows } from "./EngineField";
import { engineWords } from "./engines";
import type { EngineChoice } from "./Overview";
import { Head, type Go } from "./parts";
import { isMade, nameOfPlace, type Made, type PageId, type Place } from "./pages";
import { checkWords } from "./sayings";
import type { SessionState } from "./session";
import { lackOf, type Lack, type Step, type StepId } from "./steps";
import { blockTitleOf, type View } from "./view";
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
  gearbox: W("Виберіть коробку передач"),
};

/** A digital model needs no hands: it is put on as soon as its data are here. */
const aheadWords = (id: StepId, { model }: SessionState): string => (id === "cable" && model !== null ? T("Цифрова модель під’єднається сама") : T(AHEAD[id]));

/** Why a page has nothing for this car: said in place of the steps, for no step leads to it. */
const OLD_DATA = W("Дані на цьому комп’ютері старші за програму. Якщо у вас є код доступу, запустіть ProwlOne DX з інтернетом: нові дані завантажаться самі.");
const LACK: Record<Made, Partial<Record<Lack, readonly [title: string, words: string]>>> = {
  crashes: {
    car: [
      W("З цього авто запис про аварії не прочитати"),
      W("Блок подушок зберігає удар так, що його можна прочитати, приблизно з 2010 року, і то не в усіх моделей. Цієї моделі з таким роком серед них немає."),
    ],
    data: [W("Читання записів про аварії в даних ще немає"), OLD_DATA],
    none: [W("Блок подушок не дає запису про аварії"), W("На запит він відповів відмовою. Чи були в авто аварії, звідси не видно.")],
  },
  alarm: {
    car: [
      W("З цього авто пам’ять сигналізації не прочитати"),
      W("Що вмикало сигналізацію, блок кузова пам’ятає приблизно з 2010 року, і то не в усіх моделей. Цієї моделі з таким роком серед них немає."),
    ],
    data: [W("Читання пам’яті сигналізації в даних ще немає"), OLD_DATA],
    none: [W("Блок кузова не дає пам’яті сигналізації"), W("На запит він відповів відмовою. Що вмикало сигналізацію, звідси не видно.")],
  },
  terrain: {
    car: [
      W("Це авто не рахує, де ним їздили"),
      W("Кілометри й години бездоріжжям рахують Land Rover і Range Rover з перемикачем Terrain Response, і то не всі. Цього авто серед них немає."),
    ],
    data: [W("Читання лічильників бездоріжжя в даних ще немає"), OLD_DATA],
    none: [W("Блок не дає лічильників бездоріжжя"), W("На запит він відповів відмовою. Чи їздило авто бездоріжжям, звідси не видно.")],
  },
  stopstart: {
    car: [
      W("Для цього авто перевірки стоп-старту немає"),
      W("Вона є лише для авто, у яких двигун сам зупиняється на світлофорі й сам заводиться. Цієї моделі з таким роком і двигуном серед них немає."),
    ],
    data: [W("Перевірки стоп-старту в даних ще немає"), OLD_DATA],
  },
  misfire: {
    car: [
      W("Для цього двигуна такої перевірки немає"),
      W("Її мають лише бензинові двигуни, і то не всі: у найстарших і найновіших авто запитати двигун про це не вийде."),
    ],
    data: [W("Перевірки пропусків запалювання в даних ще немає"), OLD_DATA],
  },
  gearbox: {
    car: [
      W("Для цієї коробки такої перевірки немає"),
      W("Вона є лише для автоматичних коробок, і то не для всіх. Коробки цього авто серед них немає."),
    ],
    data: [W("Перевірки коробки передач у даних ще немає"), OLD_DATA],
    silent: [
      W("Блок коробки не відповідає"),
      W("Навчені значення зберігає він, а під час перевірки авто він мовчав. Перевірте авто ще раз на «Огляді». Механічна коробка такого блока не має."),
    ],
  },
  fueltrim: {
    car: [
      W("Для цього двигуна такої перевірки немає"),
      W("Скільки палива додає чи забирає двигун, показують лише бензинові двигуни, і то не всі. Двигуна цього авто серед них немає."),
    ],
    data: [W("Перевірки паливної суміші в даних ще немає"), OLD_DATA],
  },
  chain: {
    car: [
      W("Для цього двигуна такої перевірки немає"),
      W("Виміряти, наскільки розтягнувся ланцюг ГРМ, можна лише в дизеля 2.0, який ставили приблизно від 2015 року. Двигун цього авто інший."),
    ],
    data: [W("Перевірки ланцюга ГРМ у даних ще немає"), OLD_DATA],
  },
  adblue: {
    car: [
      W("Для цього авто такої перевірки немає"),
      W("Вона є лише для дизелів від 2015 року, які очищають вихлоп рідиною AdBlue, і то не для всіх. Цього авто з його двигуном серед них немає."),
    ],
    data: [W("Перевірки AdBlue в даних ще немає"), OLD_DATA],
    none: [
      W("Бака AdBlue в цьому авто немає"),
      W("Так каже його двигун. AdBlue мають лише ті дизелі, які очищають вихлоп цією рідиною."),
    ],
  },
};

/** The engine has none of the three. */
const NO_ENGINE_CHECKS = [
  W("Для цього двигуна таких перевірок немає"),
  W("Пропуски запалювання й паливну суміш показують бензинові двигуни, і то не всі, а розтягнення ланцюга ГРМ — дизель 2.0. Двигуна цього авто серед них немає."),
] as const;

/** The same of the page asked for; nothing where steps lead to it. */
function lackWords(place: Place, state: SessionState): readonly [title: string, words: string] | null {
  const lack = lackOf(place, state);
  if (lack === null) return null;
  if (place === "engine") return lack === "data" ? LACK.chain.data! : NO_ENGINE_CHECKS;
  return isMade(place) ? (LACK[place][lack] ?? null) : null;
}

/** The same step once it is done. */
function doneWords(id: StepId, { model, named }: SessionState): string {
  if (id === "check") return T("Блоки перевірено");
  if (id === "cable") return model === null ? T("Кабель під’єднано") : T("Цифрову модель під’єднано");
  if (id === "ignition") return T("Запалювання ввімкнено");
  return named?.engine == null ? T("Двигун відомий") : T("Двигун: {engine}", { engine: engineWords(named.engine) });
}

/** What the steps' own keys do. */
export interface Hands {
  onCode: () => void;
  onBringAgain: () => void;
  onAskAgain: () => void;
  /** To the digital model's page, for a person with no cable at hand. */
  onModel: () => void;
  onIgnition: () => void;
  onGearbox: (automatic: boolean) => void;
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
          <div>{step.state === "now" ? <Now {...props} id={step.id} /> : <b>{step.state === "done" ? doneWords(step.id, state) : aheadWords(step.id, state)}</b>}</div>
        </li>
      ))}
    </ol>
  );
}

/** In the place of an open page the car has left: the ignition is off, or the check has begun anew. */
export function Closed({ page, go, ...rest }: Props & { page: PageId; go: Go }) {
  const lack = lackWords(page, rest.state);
  return (
    <>
      <Head page={page} go={go} />
      <div className="panel closed">
        <div className="panelhead">
          <h3>{lack === null ? T("Спершу зробіть це") : T(lack[0])}</h3>
        </div>
        <p className="muted">{lack === null ? T("Сторінка відкриється сама, щойно все буде готово.") : T(lack[1])}</p>
        {lack === null ? <Steps {...rest} /> : null}
      </div>
    </>
  );
}

/**
 * The window that a press on a closed page opens over the page a person is on (2026-12-27): what is to be done first. It
 * follows what they do, and after the last step the page they pressed opens by itself.
 */
export function First({ place, onClose, ...rest }: Props & { place: Place; onClose: () => void }) {
  const lack = lackWords(place, rest.state);
  return (
    <>
      <h3 id="dlgtitle">{lack === null ? T("Спершу зробіть це") : T(lack[0])}</h3>
      <p id="dlgdesc">
        {lack !== null
          ? T(lack[1])
          : place === "own"
            ? T("Сесії цього авто відкриються самі, щойно все буде готово.")
            : T("Сторінка «{page}» відкриється сама, щойно все буде готово.", { page: nameOfPlace(place) })}
      </p>
      {lack === null ? <Steps {...rest} /> : null}
      <div className="dialogbtns">
        <button className="secondary" type="button" onClick={onClose}>
          {T("Закрити")}
        </button>
      </div>
    </>
  );
}

/** The step that waits: what it is, how it is done, and the key that does it. */
function Now({ id, state, view, engine, onCode, onBringAgain, onAskAgain, onModel, onIgnition, onGearbox }: Props & { id: StepId }) {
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
  if (id === "gearbox") {
    return (
      <>
        <b>{T("Виберіть коробку передач")}</b>
        <p>{T("Авто не каже, яка в нього коробка, а кроки перевірки для них різні.")}</p>
        <div className="englist" role="group" aria-label={T("Виберіть коробку передач")}>
          <button className="pickopt" type="button" onClick={() => onGearbox(true)}>
            {T("Автоматична")}
          </button>
          <button className="pickopt" type="button" onClick={() => onGearbox(false)}>
            {T("Механічна")}
          </button>
        </div>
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
              {T("До цифрової моделі →")}
            </button>
          ) : null}
        </div>
      ) : null}
    </>
  );
}

/** How far the check has come, and which block is asked now. */
export function Progress({ state, view }: { state: SessionState; view: View }) {
  if (state.doing === "engine") return <p className="progress">{T("Перевірка почнеться, щойно ви виберете двигун. Об’єм і пальне вказано в документах на авто.")}</p>;
  const waited = state.now === null ? 0 : Math.floor((performance.now() - state.now.since) / 1000);
  const now =
    view.now === null
      ? ""
      : T("Зараз: {block}", { block: view.now.id === view.now.name ? view.now.id : blockTitleOf(view.now) }) +
        (waited >= WAIT_SAID ? ` · ${T("чекаю відповіді {s} с", { s: waited })}` : "");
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
      {checkWords(state, view)}
      <div className="asking">{now}</div>
      <div className="bar">
        <i style={{ width: `${view.known ? Math.round((100 * view.asked) / view.known) : 0}%` }} />
      </div>
    </div>
  );
}
