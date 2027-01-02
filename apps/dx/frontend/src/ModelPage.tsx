import { useEffect, useId, useMemo, useState } from "react";
import { askOf } from "./asks";
import { useAtRow } from "./atRow";
import { carFits, pictureOf, yearsOf, type Car } from "./cars";
import { engineRows, type Engine } from "./engines";
import {
  ADBLUE_OVERFULL,
  ANOTHERS_AIRBAGS,
  BONNET_SWITCH,
  canShow,
  CRASHED,
  DRESSED,
  ERASED_COUNTERS,
  HEALTHY,
  isFaults,
  LAST_FAULTS,
  MISFIRING,
  NIGHT_OF_ALARMS,
  ROUGH_GROUND,
  SHORT_OF_FUEL,
  SILENT_LINE,
  SLIPPING_GEARBOX,
  SLOW_ENGINE,
  STRETCHED_CHAIN,
  STRUCK,
  SUCKS_AIR,
  TWICE_CRASHED,
  WARNS_OF_ADBLUE,
  WORN_GEARBOX,
  YOUNG_GEARBOX,
  type Model,
} from "./model";
import { Head, Sign, type Go } from "./parts";
import { checkWords } from "./sayings";
import type { SessionState } from "./session";
import { InProgram } from "./show/InProgram";
import { isShown, show } from "./show/show";
import type { View } from "./view";
import { T, W } from "./words";

/** What a person does with the digital model; every press is taken at once, and the core puts the model together meanwhile. */
export interface ModelHands {
  /** Another car, with the engine it had where the years alone are others. */
  onCar: (car: Car, engine: Engine | undefined) => void;
  onEngine: (engine: Engine) => void;
  onScenario: (scenario: number) => void;
  onLowBattery: (low: boolean) => void;
  onIgnition: (on: boolean) => void;
  onAgain: () => void;
  onDisconnect: () => void;
}

/**
 * The digital model in place of a car (the owner, 2026-12-28: «якщо ми її оформимо в одному стилі з існуючими назвами
 * сторінок, і по кліку розгортаємо робоче вікно з правої сторони»): the catalogue in his pictures, and beside it what the
 * chosen one is, what is wrong with it, and its ignition.
 */
export function ModelPage({ state, view, go, ...hands }: ModelHands & { state: SessionState; view: View | null; go: Go }) {
  const { cars, model } = state;
  return (
    <>
      <Head page="model" go={go} />
      <div className="split rtsplit mmain">
        <Catalogue cars={cars} chosen={model?.car ?? null} onCar={(car) => hands.onCar(car, undefined)} />
        <div className="panel mside">
          {model === null ? (
            <>
              <div className="panelhead">
                <h3>{T("Виберіть авто")}</h3>
              </div>
              <p>{T("Натисніть на авто в каталозі, і DX складе його цифрову модель: ті самі блоки, коди й перевірки, що в справжнього авто цих років.")}</p>
              <p className="muted">{T("Кабель і саме авто для цього не потрібні. Числа в моделі вигадані.")}</p>
            </>
          ) : (
            <Chosen {...hands} state={state} view={view} model={model} />
          )}
        </div>
      </div>
    </>
  );
}

/** The cars known by one name, the newest years last. */
interface Kind {
  make: Car["make"];
  name: string;
  cars: Car[];
}

function kindsOf(cars: Car[]): Kind[] {
  const kinds = new Map<string, Kind>();
  for (const car of cars) {
    const kind = kinds.get(`${car.make} ${car.model}`);
    if (kind === undefined) kinds.set(`${car.make} ${car.model}`, { make: car.make, name: car.model, cars: [car] });
    else kind.cars.push(car);
  }
  return [...kinds.values()];
}

/** The longest name stands on one line of its tile as the others do. */
const LONG_NAME = 20;
const shortName = (name: string): string => (name.length > LONG_NAME ? name.replace(/^Range Rover /, "") : name);

function Catalogue({ cars, chosen, onCar }: { cars: Car[]; chosen: Car | null; onCar: (car: Car) => void }) {
  const [asked, setAsked] = useState("");
  const kinds = useMemo(() => kindsOf(cars), [cars]);
  // A year typed finds the car of that year, not only the model.
  const found = kinds.flatMap((kind) => {
    const fits = kind.cars.filter((car) => carFits(car, asked));
    const own = fits.filter(isShown);
    return fits.length === 0 ? [] : [{ ...kind, newest: own.length > 0 ? own[own.length - 1] : fits[fits.length - 1] }];
  });
  const first = found.find(({ newest }) => isShown(newest));
  return (
    <div className="panel mcat">
      <div className="panelhead">
        <h3 id="mcatt">{T("Каталог")}</h3>
        <input
          className="pickq mfind"
          type="search"
          value={asked}
          placeholder={T("Пошук: модель, рік, код")}
          aria-label={T("Пошук моделі")}
          autoComplete="off"
          onChange={(event) => setAsked(event.target.value)}
          onKeyDown={(event) => {
            if (event.key !== "Enter" || first === undefined) return;
            event.preventDefault();
            onCar(first.newest);
          }}
        />
      </div>
      <InProgram of="models" />
      <div className="mlist" role="group" aria-labelledby="mcatt">
        {(["Jaguar", "Land Rover"] as const).map((make) => {
          const own = found.filter((kind) => kind.make === make);
          return own.length === 0 ? null : [
            <div className="eyebrow" key={make}>
              {make}
            </div>,
            <div className="mgrid" key={`${make} cars`}>
              {own.map(({ name, cars: years, newest }) => {
                const on = chosen !== null && years.some((car) => car.key === chosen.key);
                const shown = on ? chosen : newest;
                const picture = pictureOf(shown, shown.from);
                return (
                  <button
                    className={on ? "mcar on" : "mcar"}
                    type="button"
                    key={name}
                    aria-pressed={on}
                    disabled={!isShown(newest)}
                    onClick={() => {
                      if (!on || !carFits(chosen, asked)) onCar(newest);
                    }}
                  >
                    {picture === null ? <span className="nopic" /> : <img src={picture} alt="" width={960} height={469} />}
                    <span>{shortName(name)}</span>
                    {on ? (
                      <span className="ok" aria-hidden="true">
                        <svg viewBox="0 0 24 24">
                          <path d="M5 12.5l4.5 4.5L19 7.5" />
                        </svg>
                      </span>
                    ) : null}
                  </button>
                );
              })}
            </div>,
          ];
        })}
        {found.length === 0 ? <div className="picknone">{T("Нічого не знайдено.")}</div> : null}
      </div>
    </div>
  );
}

/** Why a trouble is not for the car chosen: it has no such line or record, or SDD has no check for that of its engine or its gearbox. */
const NOT_THIS_CAR = W("не для цього авто");
const NOT_THIS_ENGINE = W("не для цього двигуна");
const NOT_THIS_GEARBOX = W("не для цієї коробки");
const TROUBLES: ReadonlyArray<{ scenario: number; name: string; why: string }> = [
  { scenario: MISFIRING, name: W("Пропуски запалювання"), why: NOT_THIS_ENGINE },
  { scenario: SUCKS_AIR, name: W("Підсмоктується повітря"), why: NOT_THIS_ENGINE },
  { scenario: SHORT_OF_FUEL, name: W("Бракує палива"), why: NOT_THIS_ENGINE },
  { scenario: STRETCHED_CHAIN, name: W("Розтягнутий ланцюг ГРМ"), why: NOT_THIS_ENGINE },
  { scenario: WORN_GEARBOX, name: W("Зношений фрикціон коробки"), why: NOT_THIS_GEARBOX },
  { scenario: YOUNG_GEARBOX, name: W("Коробка ще вчиться"), why: NOT_THIS_GEARBOX },
  { scenario: SLIPPING_GEARBOX, name: W("Четверта передача не вмикається"), why: NOT_THIS_GEARBOX },
  { scenario: WARNS_OF_ADBLUE, name: W("Попередження про AdBlue"), why: NOT_THIS_ENGINE },
  { scenario: ADBLUE_OVERFULL, name: W("Переповнений бак AdBlue"), why: NOT_THIS_ENGINE },
  { scenario: CRASHED, name: W("Аварія з подушками"), why: NOT_THIS_CAR },
  { scenario: STRUCK, name: W("Удар без подушок"), why: NOT_THIS_CAR },
  { scenario: TWICE_CRASHED, name: W("Дві аварії"), why: NOT_THIS_CAR },
  { scenario: ANOTHERS_AIRBAGS, name: W("Блок подушок від іншого авто"), why: NOT_THIS_CAR },
  { scenario: NIGHT_OF_ALARMS, name: W("Сигналізація вночі"), why: NOT_THIS_CAR },
  { scenario: BONNET_SWITCH, name: W("Датчик капота"), why: NOT_THIS_CAR },
  { scenario: ROUGH_GROUND, name: W("Їздило бездоріжжям"), why: NOT_THIS_CAR },
  { scenario: ERASED_COUNTERS, name: W("Стерті лічильники бездоріжжя"), why: NOT_THIS_CAR },
  { scenario: DRESSED, name: W("Скручений пробіг"), why: NOT_THIS_CAR },
  { scenario: SLOW_ENGINE, name: W("Двигун відповідає довго"), why: NOT_THIS_CAR },
  { scenario: SILENT_LINE, name: W("Мовчить лінія {line}"), why: NOT_THIS_CAR },
];

function Chosen({ state, view, model, ...hands }: ModelHands & { state: SessionState; view: View | null; model: Model }) {
  const { car, engine, scenario, shows } = model;
  const id = useId();
  const years = state.cars.filter((one) => one.make === car.make && one.model === car.model && isShown(one));
  const engines = engineRows(car);
  // What this car can show stands first, and what it cannot after it: the list grows with every check, and a low window has the
  // first of it in sight.
  const offered = TROUBLES.filter(({ scenario: of }) => show()?.troubles.includes(of) ?? true);
  const troubles = [true, false].flatMap((can) => offered.filter(({ scenario: of }) => canShow(of, shows) === can));
  const option = (of: number, name: string, why?: string) => {
    const has = canShow(of, shows);
    return (
      <label className={!has ? "mopt off" : scenario === of ? "mopt on" : "mopt"} key={of}>
        <input type="radio" name={id} checked={scenario === of} disabled={!has} onChange={() => hands.onScenario(of)} />
        <span>{name}</span>
        {has || why === undefined ? null : <small>{why}</small>}
      </label>
    );
  };
  return (
    <>
      <div className="panelhead">
        <h3>{car.model}</h3>
      </div>
      <label className="mfield">
        <span className="eyebrow">{T("Роки випуску")}</span>
        <select
          className="lvsel"
          value={car.key}
          onChange={(event) => {
            const next = years.find((one) => one.key === event.target.value);
            if (next !== undefined) hands.onCar(next, engineRows(next).find((row) => row.engine.id === engine?.id)?.engine);
          }}
        >
          {years.map((one) => (
            <option key={one.key} value={one.key}>
              {`${yearsOf(one)} · ${one.programme}`}
            </option>
          ))}
        </select>
      </label>
      <label className="mfield">
        <span className="eyebrow">{T("Двигун")}</span>
        <select
          className="lvsel"
          value={engine?.id ?? ""}
          onChange={(event) => {
            const next = engines.find((row) => row.engine.id === event.target.value);
            if (next !== undefined) hands.onEngine(next.engine);
          }}
        >
          {engines.map((row) => (
            <option key={row.engine.id} value={row.engine.id}>
              {row.words}
            </option>
          ))}
        </select>
      </label>
      <h4 className="mwhat" id={`${id}what`}>
        {T("Що з авто")}
      </h4>
      <div className="mopts" role="radiogroup" aria-labelledby={`${id}what`} ref={useAtRow(".mopt.on")}>
        {option(HEALTHY, T("Справне авто"))}
        <div className={isFaults(scenario) ? "mopt on" : "mopt"}>
          <label>
            <input type="radio" name={id} checked={isFaults(scenario)} onChange={() => hands.onScenario(model.faults)} />
            <span>{T("Несправності")}</span>
          </label>
          <Stepper model={model} onScenario={hands.onScenario} />
        </div>
        {troubles.map(({ scenario: of, name, why }) => option(of, T(name, { line: "MS-CAN" }), T(why)))}
      </div>
      <button className="pickbtn mlow" type="button" aria-pressed={model.lowBattery} onClick={() => hands.onLowBattery(!model.lowBattery)}>
        {T("Низька напруга АКБ")}
        <span className="track" aria-hidden="true" />
      </button>
      <Foot {...hands} state={state} view={view} model={model} />
    </>
  );
}

/** Which of its sets of faults the model has: stepped, or typed. */
function Stepper({ model, onScenario }: { model: Model; onScenario: (scenario: number) => void }) {
  const last = show()?.faults ?? LAST_FAULTS;
  const [typed, setTyped] = useState(String(model.faults));
  useEffect(() => setTyped(String(model.faults)), [model.faults]);
  const settle = (pressed: boolean) => {
    const asked = Math.max(1, Math.min(last, Number.parseInt(typed, 10) || model.faults));
    setTyped(String(asked));
    // The field was only passed through: what is wrong with the car stays.
    if (pressed || asked !== model.faults) onScenario(asked);
  };
  return (
    <span className="scen">
      <Sign says={T("Попередній набір несправностей")} disabled={model.faults <= 1} onClick={() => onScenario(model.faults - 1)}>
        ‹
      </Sign>
      <input
        type="number"
        min={1}
        max={last}
        step={1}
        inputMode="numeric"
        value={typed}
        aria-label={T("Набір несправностей, від 1 до {n}", { n: last })}
        onChange={(event) => setTyped(event.target.value)}
        onBlur={() => settle(false)}
        onKeyDown={(event) => {
          if (event.key === "Enter") settle(true);
        }}
      />
      <Sign says={T("Наступний набір несправностей")} disabled={model.faults >= last} onClick={() => onScenario(model.faults + 1)}>
        ›
      </Sign>
    </span>
  );
}

/** The one step the page is for, always in sight at its foot, and in a line what the model is doing now. */
function Foot({ state, view, model, onIgnition, onAgain, onDisconnect }: ModelHands & { state: SessionState; view: View | null; model: Model }) {
  const ask = askOf(state);
  const failed = !state.connected && ask.key === "bring";
  const says = !state.connected
    ? `${ask.title}. ${ask.words}`
    : !model.ignition
      ? T("DX перевірить блоки, як у справжньому авто. Числа вигадані.")
      : state.stage === 3
        ? T("Блоки перевірено. Сторінки ліворуч відкрито.")
        : state.stage === 2 && view !== null && state.survey !== null
          ? `${checkWords(state, view)}.`
          : T("Запалювання ввімкнено. Читаю номер кузова.");
  return (
    <div className="mgo">
      {failed ? (
        <button className="primary" type="button" onClick={onAgain}>
          {T("Спробувати ще раз")}
        </button>
      ) : (
        <button className={model.ignition ? "secondary" : "primary"} type="button" onClick={() => onIgnition(!model.ignition)}>
          {model.ignition ? T("Вимкнути запалювання") : T("Увімкнути запалювання")}
        </button>
      )}
      <p role="status">{says}</p>
      {show() === null ? (
        <button className="secondary" type="button" onClick={onDisconnect}>
          {T("Від’єднати модель")}
        </button>
      ) : null}
    </div>
  );
}
