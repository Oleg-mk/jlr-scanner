import { useRef, useState } from "react";
import emblem from "../../../look/brand/prowlone-dx-wide.webp";
import { askOf } from "./asks";
import { pictureOf } from "./cars";
import { EngineField } from "./EngineField";
import { engineInNumber, enginePicture, engineShort, engineWords, enginesOf, fuelWord, type Engine } from "./engines";
import { EngineOutline } from "./icons";
import { Empty, FaultCard, Head, Legend, SaveFile, Stat, type Go } from "./parts";
import { noCodes, unitText } from "./sayings";
import type { SessionState } from "./session";
import { ANSWERED, answerText, blockTitleOf, lineName, linesOf, routeName, SILENT, type Block, type View } from "./view";
import { Progress } from "./Waits";
import { blocks as blocksWord, codes as codesWord, counts, decimal, inBlocks, T, unit, whole } from "./words";

/** The owner's drawing with the rain of codes, whole (2026-12-27): it stands where there is no car to show yet. */
export const Emblem = () => <img className="emblem breathe" src={emblem} width={1280} height={827} alt="" aria-hidden="true" />;

export interface EngineChoice {
  open: boolean;
  /** The engine under the pointer or the keys while the list is open. */
  peek: Engine | undefined;
  toggle: () => void;
  close: () => void;
  look: (engine: Engine) => void;
  choose: (engine: Engine) => void;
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
  onIgnition: () => void;
  onRecheck: () => void;
  onReport: (opener: HTMLElement) => void;
  onSave: (label: string) => Promise<string | null>;
}

export function Overview(props: Props) {
  const { state, view, go } = props;
  // Its blocks are known a moment after the car is: till then there is nothing to count.
  const met = state.survey === null ? null : view;
  return (
    <>
      <Head page="overview" go={go}>
        <NextStep {...props} />
      </Head>
      {view === null ? <Waiting {...props} /> : <CarPlates {...props} view={view} />}
      <div className="stats">{met === null ? <NoTiles /> : <Tiles view={met} state={state} />}</div>
      {met === null ? <NoLists /> : <Lists view={met} state={state} go={go} />}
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

/** Before a car is named: what is missing, and what the person does about it. */
function Waiting({ state, onData, onCode, onBringAgain, onAskAgain, onIgnition, onSave }: Props) {
  const { data, stage, trouble } = state;
  const { title, words, key, code, file } = askOf(state);
  const press = key === null ? null : { bring: onBringAgain, ask: onAskAgain, ignition: onIgnition }[key];
  return (
    <div className="hero">
      <div className="vehicle">
        <div className="eyebrow" style={{ color: "var(--gold)" }}>
          ProwlOne DX
        </div>
        <h3>{title}</h3>
        <div className="model">{words}</div>
        {code ? <CodeField asked={data.state === "withheld" ? data.code : ""} onCode={onCode} onData={onData} /> : null}
        {trouble !== null && stage === 0 ? <div className="model muted">{T("Кабель є, але під’єднатися не вдалося. Вийміть його з комп’ютера і вставте знову.")}</div> : null}
        {press !== null || file ? (
          <div className="herostep headbtns">
            {press !== null ? (
              <button className="primary" type="button" onClick={press}>
                {key === "ignition" ? T("Увімкнути запалювання") : T("Спробувати ще раз")}
              </button>
            ) : null}
            {file ? <SaveFile save={onSave} /> : null}
          </div>
        ) : null}
      </div>
      <div className="car">
        <Emblem />
      </div>
    </div>
  );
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
        <EngineField named={view.named} choice={engine} awaited={state.doing === "engine"} />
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
  // Nothing is asked before the engine is chosen, and a nought would say that something was.
  const waits = state.doing === "engine";
  const nobody = waits
    ? T("після вибору двигуна")
    : state.stage === 3 && answered.length === 0
      ? T(nothingRead ? "блоки поки не читаємо" : "жоден блок не відповів")
      : null;
  const withCodes = new Set(faults.map((fault) => fault.block)).size;
  return (
    <>
      <Stat
        label="Блоків відомо"
        value={blocks.length}
        words={
          waits
            ? [T("перевірку ще не почато")]
            : [
                `${answered.length} ${counts(answered.length, "відповідає", "відповідають", "відповідають")}`,
                ...(behind ? [T("{n} за шлюзом", { n: behind })] : []),
                ...(unseen ? [T("{n} не бачить шлюз", { n: unseen })] : []),
                ...(failed ? [T("{n} не вдалося прочитати", { n: failed })] : []),
                ...(unread ? [T("{n} поки не читаємо", { n: unread })] : []),
              ]
        }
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
      {waits || (state.stage === 3 && nothingRead) ? (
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
  // None of them has been asked yet.
  if (on.every((block) => block.state === "pending")) return <>{blocksWord(on.length)}</>;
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
