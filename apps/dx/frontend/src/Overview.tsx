import { useRef, useState } from "react";
import emblem from "../../../look/brand/prowlone-dx-wide.webp";
import { pictureOf } from "./cars";
import type { Refusal } from "./cloud";
import { EngineField } from "./EngineField";
import { engineInNumber, enginePicture, engineShort, engineWords, enginesOf, fuelWord, type Engine } from "./engines";
import { EngineOutline } from "./icons";
import { Empty, FaultCard, Head, Legend, SaveFile, Stat, type Go } from "./parts";
import { noCodes, unitText } from "./sayings";
import { LISTEN_SECONDS, type SessionState } from "./session";
import { ANSWERED, answerText, blockTitleOf, lineName, linesOf, routeName, SILENT, type Block, type View } from "./view";
import { blocks as blocksWord, codes as codesWord, counts, decimal, inBlocks, T, unit, W, whole } from "./words";

/** From this second on the wait for a block is said. */
const WAIT_SAID = 5;

/** The owner's drawing with the rain of codes, whole (2026-12-27): it stands where there is no car to show yet. */
export const Emblem = () => <img className="emblem breathe" src={emblem} width={1280} height={827} alt="" aria-hidden="true" />;

export interface EngineChoice {
  open: boolean;
  /** The engine under the pointer or the keys while the list is open. */
  peek: Engine | null | undefined;
  toggle: () => void;
  close: () => void;
  look: (engine: Engine | null) => void;
  choose: (engine: Engine | null) => void;
}

interface Props {
  state: SessionState;
  view: View | null;
  go: Go;
  engine: EngineChoice;
  onData: () => void;
  onCode: (code: string) => void;
  onBringAgain: () => void;
  onAskAgain: () => void;
  onRecheck: () => void;
  onReport: (opener: HTMLElement) => void;
  onSave: (label: string) => Promise<string | null>;
}

export function Overview(props: Props) {
  const { state, view, go } = props;
  return (
    <>
      <Head page="overview" go={go}>
        <NextStep {...props} />
      </Head>
      {view === null ? <Waiting {...props} /> : <CarPlates {...props} view={view} />}
      <div className="stats">{view === null ? <NoTiles /> : <Tiles view={view} state={state} />}</div>
      {view === null ? <NoLists /> : <Lists view={view} state={state} go={go} />}
    </>
  );
}

/**
 * After the check, one main step by what it found: to the codes, to the report, or the check again where a whole line was
 * silent or the car on the cable has still to be met. The report and the check again stand beside it always (2026-12-26).
 */
function NextStep({ state, view, go, onRecheck, onReport }: Props) {
  if (view === null || state.stage < 3) return null;
  const { connected, supply, model, here } = state;
  // Not without a car, nor over a reading that is under way.
  const ready = connected && supply !== "none" && state.gateway === null && state.refreshing === null;
  const main =
    view.quiet.length > 0 || (ready && model === null && !here)
      ? "again"
      : view.faults.length > 0 && state.cleared.size === 0
        ? "codes"
        : "report";
  const again = (
    <button key="again" className={main === "again" ? "primary" : "secondary"} type="button" disabled={!ready} onClick={onRecheck}>
      {T("Перевірити ще раз")}
    </button>
  );
  const report = (
    <button key="report" className={main === "report" ? "primary" : "secondary"} type="button" onClick={(event) => onReport(event.currentTarget)}>
      {T("Звіт перевірки")}
    </button>
  );
  // The main one stands last, as in a dialog.
  if (main === "again") return [report, again];
  if (main === "report") return [again, report];
  return [
    again,
    report,
    <button key="codes" className="primary" type="button" onClick={() => go("faults")}>
      {T("До кодів несправностей →")}
    </button>,
  ];
}

/** Why our server did not give the data, and what the person does about it. */
const WHY: Record<Refusal, string> = {
  offline: W("Сервер не відповідає. Перевірте інтернет і спробуйте ще раз."),
  unknown: W("Такого коду немає. Звірте його з кодом у листі."),
  ended: W("Цей код уже не діє. Напишіть нам, і ми дамо новий."),
  clock: W("На цьому комп’ютері неправильна дата, тому дані не відкриваються. Виправте її і спробуйте ще раз."),
  disk: W("Дані не вдалося записати на цей комп’ютер. Перевірте, чи є вільне місце, і спробуйте ще раз."),
  server: W("Сервер відповів не так, як мав. Спробуйте ще раз за кілька хвилин."),
  edition: W("Сервер відповів не так, як мав. Спробуйте ще раз за кілька хвилин."),
  model: W("Цей код не відкриває даних для такого авто. Напишіть нам, якщо вони вам потрібні."),
};

/** The code from our letter (ADR-0050); the file a person may have instead stands beside it. */
function CodeField({ asked, onCode, onData }: { asked: string; onCode: (code: string) => void; onData: () => void }) {
  const [typed, setTyped] = useState(asked);
  const field = useRef<HTMLInputElement>(null);
  return (
    <form
      className="codeform"
      onSubmit={(event) => {
        event.preventDefault();
        if (typed.trim() !== "") onCode(typed);
        else field.current?.focus();
      }}
    >
      <input
        ref={field}
        value={typed}
        placeholder="XXXX-XXXX-XXXX-XXXX"
        aria-label={T("Код доступу")}
        autoComplete="off"
        autoCapitalize="characters"
        spellCheck={false}
        maxLength={40}
        onChange={(event) => setTyped(event.target.value)}
      />
      <div className="headbtns">
        {/* Lit from the start: the main step of the page, and with nothing typed it leads to the field. */}
        <button className="primary" type="submit">
          {T("Завантажити дані")}
        </button>
        <button className="secondary" type="button" onClick={onData}>
          {T("Вибрати файл")}
        </button>
      </div>
    </form>
  );
}

const megabytes = (bytes: number): string => T("Завантажено {n} МБ.", { n: decimal((bytes / 1_000_000).toFixed(1)) });

/** Before a car is named: what is missing, and what the person does about it. */
function Waiting({ state, onData, onCode, onBringAgain, onAskAgain, onSave }: Props) {
  const { data, stage, naming, model, trouble, supply, part, came } = state;
  let title = T("Під’єднайте кабель");
  let words = T("MongoosePro JLR — у діагностичний роз’єм під панеллю з боку водія. Далі все відбудеться само.");
  let button: React.ReactNode = null;
  // What was asked and what came back is in the session's file: where the car is not known, we need it most (2026-12-26).
  let file: React.ReactNode = null;
  let field: React.ReactNode = null;
  if (data.state === "absent" || data.state === "refused" || data.state === "withheld") {
    title = data.state === "absent" ? T("Введіть код доступу") : T("Даних ще немає");
    words =
      data.state === "absent"
        ? T("Код є в листі від ProwlOne. За ним застосунок завантажить дані вашого авто, і воно перевірятиметься й без інтернету. На сервер ідуть лише код, модель і версія застосунку, без VIN.")
        : data.state === "withheld"
          ? T(WHY[data.why])
          : T("Обраний файл не підійшов. Візьміть той, який ви отримали від ProwlOne, таким, як він прийшов, або введіть код доступу.");
    field = <CodeField asked={data.state === "withheld" ? data.code : ""} onCode={onCode} onData={onData} />;
  } else if (data.state === "coming") {
    title = T("Завантажую дані");
    words = `${T("Це кілька мегабайтів.")} ${megabytes(came)}`;
  } else if (part !== null) {
    const name = part.named.car.model;
    if (part.why === null) {
      title = T("Завантажую дані: {model}", { model: name });
      words = `${T("Для кожної моделі це потрібно один раз.")} ${megabytes(came)}`;
    } else {
      title = T("{model}: даних ще немає", { model: name });
      words = part.why === "model" && part.models !== null ? opensOnly(part.models, state) : T(WHY[part.why]);
      button = (
        <button className="primary" type="button" onClick={onBringAgain}>
          {T("Спробувати ще раз")}
        </button>
      );
    }
  } else if (stage >= 1) {
    title = T("Увімкніть запалювання");
    words = T("Двигун заводити не треба. Щойно запалювання ввімкнеться, ProwlOne DX прочитає номер кузова і конфігурацію авто.");
    if (model === null && supply === "none") {
      title = T("Вставте кабель у діагностичний роз’єм авто");
      words = T("Роз’єм — під панеллю з боку водія. Якщо кабель уже там, акумулятор розряджений повністю.");
    }
    if (model === null && naming === "silent") {
      words = T("Авто не відповідає. Увімкніть запалювання, двигун заводити не треба, і спробуйте ще раз. Авто старше 2006 року можна вибрати ліворуч зі списку.");
      button = (
        <button className="primary" type="button" onClick={onAskAgain}>
          {T("Спробувати ще раз")}
        </button>
      );
      file = <SaveFile save={onSave} />;
    }
    if (naming === "stranger") {
      title = T("Такого авто в даних немає");
      words = T("Авто назвало свій VIN: {vin}. Якщо ви знаєте модель і рік, виберіть їх ліворуч зі списку.", { vin: state.stranger ?? "" });
      if (model === null) file = <SaveFile save={onSave} />;
    }
  }
  return (
    <div className="hero">
      <div className="vehicle">
        <div className="eyebrow" style={{ color: "var(--gold)" }}>
          ProwlOne DX
        </div>
        <h3>{title}</h3>
        <div className="model">{words}</div>
        {field}
        {trouble !== null && stage === 0 ? <div className="model muted">{T("Кабель є, але під’єднатися не вдалося. Вийміть його з комп’ютера і вставте знову.")}</div> : null}
        {button !== null || file !== null ? (
          <div className="herostep headbtns">
            {button}
            {file}
          </div>
        ) : null}
      </div>
      <div className="car">
        <Emblem />
      </div>
    </div>
  );
}

/** The models a code opens, by the names a person knows them by. */
function opensOnly(programmes: string[], { cars }: SessionState): string {
  const models = [...new Set(cars.filter((car) => programmes.includes(car.programme)).map((car) => car.model))];
  return T("Ваш код відкриває: {models}. Якщо вам потрібна й ця модель, напишіть нам.", { models: models.join(", ") });
}

function CarPlates({ state, view, go, engine }: Props & { view: View }) {
  const { car, year, vin, decoded } = view.named;
  const named = engineInNumber(decoded);
  const name = `${car.model}${named === null ? "" : ` ${engineShort(named)}`}`;
  const picture = pictureOf(car, year);
  return (
    <div className="hero three">
      <div className="vehicle">
        <div className="eyebrow" style={{ color: "var(--gold)" }}>
          {`${car.make} / ${car.model}`.toUpperCase()}
        </div>
        <div className="nameline">
          <h3 className={name.length > 24 ? "long longest" : name.length > 14 ? "long" : undefined}>{name}</h3>
          <div className="model">{`${car.programme} · ${year}`}</div>
        </div>
        <div className="vin">VIN: {vin ?? "—"}</div>
        <EngineField named={view.named} choice={engine} />
        {state.stage === 2 ? <Progress state={state} view={view} /> : <MileageLine view={view} go={go} />}
      </div>
      <EnginePlate named={view.named} choice={engine} />
      <div className="car">
        {picture === null ? <Emblem /> : <img src={picture} width={960} height={469} alt={`${car.make} ${car.model}`} />}
      </div>
    </div>
  );
}

/** The engine on a plate of its own, beside the choice; while the list is open, the one being looked at. */
function EnginePlate({ named, choice }: { named: View["named"]; choice: EngineChoice }) {
  const list = enginesOf(named.car);
  const shown = !choice.open ? named.engine : choice.peek === undefined ? (named.engine ?? list[0] ?? null) : choice.peek;
  const picture = enginePicture(shown);
  const byNumber = engineInNumber(named.decoded);
  const name =
    picture?.name ??
    (byNumber === null
      ? T("Двигун не визначено")
      : [`${decimal(byNumber.litres.toFixed(1))} ${unit("L")}`, byNumber.layout, fuelWord(byNumber.fuel)].filter(Boolean).join(" · "));
  return (
    <div className="car engine">
      {picture === null ? <EngineOutline /> : <img src={picture.url} width={picture.width} height={picture.height} alt="" />}
      <div className="engcap">
        <b>{name}</b>
        <span>{shown !== null ? engineWords(shown) : list.length > 1 ? T("Оберіть його ліворуч") : ""}</span>
      </div>
    </div>
  );
}

function Progress({ state, view }: { state: SessionState; view: View }) {
  const { doing } = state;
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

function MileageLine({ view, go }: { view: View; go: Go }) {
  if (view.mileage === null) return null;
  const { value, unit: of, same } = view.mileage;
  return (
    <button className="herolink" type="button" onClick={() => go("mileage")}>
      {T("Пробіг {km} · однаковий у {n} {where} →", {
        km: `${whole(value)} ${unitText(of)}`,
        n: same,
        where: inBlocks(same),
      }).replace(" →", "\u00a0→")}
    </button>
  );
}

const NoTiles = () =>
  ["Блоків відомо", "Без кодів", "Коди несправностей", "Не відповідають"].map((label) => (
    <Stat key={label} label={label} value="—" words={[T("після перевірки")]} />
  ));

function Tiles({ view, state }: { view: View; state: SessionState }) {
  const { blocks, faults, quiet } = view;
  const of = (...states: Block["state"][]) => blocks.filter((block) => states.includes(block.state)).length;
  const answered = blocks.filter((block) => ANSWERED.has(block.state));
  const clean = answered.filter((block) => block.codes.length === 0 && block.state !== "mute");
  const silent = blocks.filter((block) => SILENT.has(block.state));
  const [must, fitted, absent, unknown] = [of("must"), of("in"), of("out"), of("unk")];
  const [behind, unseen, unread, failed] = [of("gate"), of("unseen"), of("notread"), of("fail")];
  const silentWords = [
    ...quiet.map((route) => T("{n} на лінії {line}", { n: blocks.filter((block) => block.state === "bus" && block.route === route).length, line: routeName(route) })),
    ...(must ? [`${must} ${counts(must, "обов’язковий", "обов’язкові", "обов’язкових")}`] : []),
    ...(fitted ? [T("{n} {w} за конфігурацією", { n: fitted, w: counts(fitted, "встановлений", "встановлені", "встановлених") })] : []),
    ...(absent ? [T("{n} не встановлено", { n: absent })] : []),
    ...(unknown ? [T("{n} не визначено", { n: unknown })] : []),
  ];
  const running = state.stage === 2 ? T("перевірка триває") : null;
  const nothingRead = blocks.every((block) => block.state === "notread");
  const nobody = state.stage === 3 && answered.length === 0 ? T(nothingRead ? "блоки поки не читаємо" : "жоден блок не відповів") : null;
  const withCodes = new Set(faults.map((fault) => fault.block)).size;
  return (
    <>
      <Stat
        label="Блоків відомо"
        value={blocks.length}
        words={[
          `${answered.length} ${counts(answered.length, "відповідає", "відповідають", "відповідають")}`,
          ...(behind ? [T("{n} за шлюзом", { n: behind })] : []),
          ...(unseen ? [T("{n} не бачить шлюз", { n: unseen })] : []),
          ...(failed ? [T("{n} не вдалося прочитати", { n: failed })] : []),
          ...(unread ? [T("{n} поки не читаємо", { n: unread })] : []),
        ]}
      />
      {nobody !== null ? (
        <>
          <Stat label="Без кодів" value="—" words={[nobody]} />
          <Stat label="Коди несправностей" value="—" words={[nobody]} />
        </>
      ) : (
        <>
          <Stat
            label="Без кодів"
            value={clean.length}
            tone="green"
            words={[T("з {n} {w}", { n: answered.length, w: counts(answered.length, "блоку, що відповів", "блоків, що відповіли", "блоків, що відповіли") })]}
          />
          <Stat
            label="Коди несправностей"
            value={faults.length}
            tone={faults.length ? "amber" : undefined}
            words={[faults.length ? T("у {n} {where}", { n: withCodes, where: inBlocks(withCodes) }) : (running ?? T("у блоках, що відповіли"))]}
          />
        </>
      )}
      {state.stage === 3 && nothingRead ? (
        <Stat label="Не відповідають" value="—" words={[nobody ?? ""]} />
      ) : (
        <Stat
          label="Не відповідають"
          value={silent.length}
          tone={must + fitted > 0 ? "red" : quiet.length ? "amber" : undefined}
          words={silentWords.length ? silentWords : [running ?? T(unread ? "усі опитані відповіли" : "усі відповіли")]}
        />
      )}
    </>
  );
}

const NoLists = () => (
  <div className="split">
    {[T("Топологія мережі"), T("Виявлені несправності")].map((title) => (
      <div className="panel" key={title}>
        <div className="panelhead">
          <h3>{title}</h3>
        </div>
        <Empty />
      </div>
    ))}
  </div>
);

/** What a line says at its head: how many of its blocks answer, or that it is silent. */
export function LineSays({ on }: { on: Block[] }) {
  const silent = on.find((block) => block.state === "bus");
  if (silent) {
    return (
      <>
        {blocksWord(on.length)} · <span className="quiet">{T("мовчить {line}", { line: routeName(silent.route) })}</span>
      </>
    );
  }
  const answer = on.filter((block) => ANSWERED.has(block.state)).length;
  return <>{`${blocksWord(on.length)} · ${answer} ${counts(answer, "відповідає", "відповідають", "відповідають")}`}</>;
}

function Lists({ view, state, go }: { view: View; state: SessionState; go: Go }) {
  const { blocks, faults } = view;
  return (
    <div className="split">
      <div className="panel">
        <div className="panelhead">
          <h3>{T("Топологія мережі")}</h3>
          <button type="button" onClick={() => go("network")}>
            {T("Повна схема →")}
          </button>
        </div>
        <div className="strips">
          {linesOf(blocks).map((line) => {
            const on = blocks.filter((block) => block.line === line);
            return (
              <div className="strip" key={line}>
                <div className="lbl">
                  <b>{lineName(line)}</b>
                  <span>
                    <LineSays on={on} />
                  </span>
                </div>
                <div className="minis">
                  {on.map((block) => (
                    <span className={`node mini st-${block.state}`} key={block.id} title={`${blockTitleOf(block)}: ${answerText(block)}`}>
                      <i className="ndot" aria-hidden="true" />
                      <b>{block.id}</b>
                      <span className="sr">{`${block.name}: ${answerText(block)}`}</span>
                    </span>
                  ))}
                </div>
              </div>
            );
          })}
          <Legend view={view} inside />
        </div>
        <Legend view={view} />
      </div>
      <div className="panel faultpanel">
        <div className="panelhead">
          <h3>{T("Виявлені несправності")}</h3>
          {faults.length ? (
            <button type="button" onClick={() => go("faults")}>
              {faults.length === 1 ? T("До коду →") : T("Усі {codes} →", { codes: codesWord(faults.length) })}
            </button>
          ) : null}
        </div>
        <div className="faultlist">
          <div className="scroll">
            {faults.length ? (
              faults.map((fault, at) => (
                <FaultCard key={`${fault.block} ${fault.code} ${at}`} fault={fault} block={blocks.find((block) => block.id === fault.block)} />
              ))
            ) : (
              <Empty>{noCodes(view, state)}</Empty>
            )}
          </div>
        </div>
        <div style={{ marginTop: 13, display: "flex", justifyContent: "flex-end" }}>
          <button className="secondary detbtn" type="button" onClick={() => go("faults")}>
            {T("Деталі")}
          </button>
        </div>
      </div>
    </div>
  );
}
