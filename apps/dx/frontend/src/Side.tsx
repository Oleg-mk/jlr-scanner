import { useEffect, useLayoutEffect, useRef, useState } from "react";
import emblem from "../../../look/brand/prowlone-dx-corner.webp";
import emblemTwice from "../../../look/brand/prowlone-dx-corner-2x.webp";
import { carFits, pictureOf, yearsOf, type Car } from "./cars";
import { Lock, PageIcon } from "./icons";
import { CHECKS, WORKSPACE, type PageId, type PageName } from "./pages";
import { canBeSilent, canBeSlow } from "./sayings";
import type { Model, SessionState } from "./session";
import { BUILT, VERSION } from "./version";
import type { View } from "./view";
import { dayShort, T } from "./words";

/** The list is open for the car on the cable, or for the model. */
export type Picking = "car" | "model" | null;

export interface SideProps {
  state: SessionState;
  view: View | null;
  page: PageId;
  /** A page that has nothing to show yet: a press on it says what is to be done first (2026-12-27). */
  isClosed: (page: PageId) => boolean;
  onPage: (page: PageId) => void;
  picking: Picking;
  onPicking: (picking: Picking) => void;
  onCar: (car: Car) => void;
  /** In a low window the model's controls fold into one row. */
  unfolded: boolean;
  onUnfold: () => void;
  onIgnition: () => void;
  onScenario: (scenario: number) => void;
  onLowBattery: () => void;
  onDisconnect: () => void;
  onPro: (opener: HTMLElement) => void;
}

export function Side(props: SideProps) {
  const { state, view, page, isClosed, onPage, picking, onPicking, onPro } = props;
  const middle = useRef<HTMLDivElement>(null);
  const opener = useRef<HTMLElement | null>(null);
  const close = () => {
    onPicking(null);
    opener.current?.focus();
  };
  return (
    <aside className="side">
      <div className="sidetop">
        <div className="brand">
          <img className="emblem" src={emblem} srcSet={`${emblem} 1x, ${emblemTwice} 2x`} width={64} height={48} alt="" aria-hidden="true" />
          <div>
            <strong>
              ProwlOne<b>DX</b>
              <span className="ed">FREE</span>
            </strong>
            <small>ENGINEERED TO DISCOVER</small>
          </div>
        </div>
        <div className="carslot">
          <CarSlot
            state={state}
            open={picking === "car"}
            onOpen={(button) => {
              opener.current = button;
              onPicking(picking === "car" ? null : "car");
            }}
          />
        </div>
      </div>
      <div className="sidemid" ref={middle}>
        {picking === null ? (
          <div className="sidemenu">
            <Menu title={T("Робочий простір")} pages={WORKSPACE} page={page} view={view} isClosed={isClosed} onPage={onPage} />
            <Menu title={T("Перевірки")} pages={CHECKS} page={page} view={view} isClosed={isClosed} onPage={onPage} />
          </div>
        ) : (
          <Picker state={state} picking={picking} onCar={props.onCar} onClose={close} />
        )}
      </div>
      <div className="sidebottom">
        <div className={["mdl", state.model ? "on" : "", props.unfolded ? "open" : ""].filter(Boolean).join(" ")}>
          <div className="eyebrow navlabel">{T("Цифрова модель")}</div>
          <button className="pickbtn mdlfold" type="button" aria-expanded={props.unfolded} aria-controls="modelbox" onClick={props.onUnfold}>
            <span>{T("Цифрова модель")}</span>
            <span aria-hidden="true">▴</span>
          </button>
          <div className="modelbox" id="modelbox" role="group" aria-label={T("Цифрова модель")}>
            {state.model === null ? (
              <button
                className="pickbtn"
                type="button"
                aria-expanded={picking === "model"}
                aria-controls="picker"
                disabled={state.cars.length === 0}
                onClick={(event) => {
                  opener.current = event.currentTarget;
                  onPicking(picking === "model" ? null : "model");
                }}
              >
                {T("Під’єднати модель")}
                <span aria-hidden="true">▾</span>
              </button>
            ) : (
              <ModelControls {...props} model={state.model} />
            )}
          </div>
        </div>
        <div className="sidefoot">
          <button className="primary" type="button" onClick={(event) => onPro(event.currentTarget)}>
            {T("Перейти на Pro")}
          </button>
          <div>{T("ProwlOne DX · Незалежний діагностичний інтерфейс")}</div>
          <small className="build">{`${T("Версія {n}", { n: VERSION })} · ${dayShort(BUILT)}`}</small>
        </div>
      </div>
    </aside>
  );
}

function Menu({
  title,
  pages,
  page,
  view,
  isClosed,
  onPage,
}: {
  title: string;
  pages: readonly PageName[];
  page: PageId;
  view: View | null;
  isClosed: (page: PageId) => boolean;
  onPage: (page: PageId) => void;
}) {
  return (
    <div>
      <div className="eyebrow navlabel">{title}</div>
      <nav className="nav" aria-label={title}>
        {pages.map(({ id, label }) => {
          const closed = isClosed(id);
          return (
            <button
              key={id}
              type="button"
              className={[page === id ? "active" : "", closed ? "closed" : ""].filter(Boolean).join(" ") || undefined}
              aria-current={page === id ? "page" : undefined}
              aria-haspopup={closed ? "dialog" : undefined}
              onClick={() => onPage(id)}
            >
              <PageIcon page={id} />
              {T(label)}
              {id === "faults" && view !== null && view.faults.length > 0 ? <span className="navcount">{view.faults.length}</span> : null}
              {closed ? (
                <>
                  <span className="sr">{T("ще закрита")}</span>
                  <Lock />
                </>
              ) : null}
            </button>
          );
        })}
      </nav>
    </div>
  );
}

/** The car of the session, or the way to choose one. */
function CarSlot({ state, open, onOpen }: { state: SessionState; open: boolean; onOpen: (button: HTMLElement) => void }) {
  const car = state.named?.car ?? state.model?.car ?? null;
  if (car === null) {
    return (
      <button
        className="pickbtn"
        type="button"
        aria-expanded={open}
        aria-controls="picker"
        disabled={state.cars.length === 0}
        onClick={(event) => onOpen(event.currentTarget)}
      >
        {T("Вибрати модель")}
        <span aria-hidden="true">▾</span>
      </button>
    );
  }
  const year = state.named?.year ?? car.from;
  const picture = pictureOf(car, year);
  return (
    <button className="carcard" type="button" aria-expanded={open} aria-controls="picker" onClick={(event) => onOpen(event.currentTarget)}>
      {picture === null ? <span /> : <img src={picture} alt="" width={960} height={469} />}
      <span>
        <span className="cname">{`${car.make} ${car.model}`}</span>
        {/* A year the car's own number gave; else the model's years: one of them is not said as the car's (2026-12-22). */}
        <span className="cmeta">{`${state.stage >= 2 && state.named?.decoded?.modelYear != null ? year : yearsOf(car)} · ${car.programme}`}</span>
        <span className="change">{T("змінити")}</span>
      </span>
    </button>
  );
}

/** The list: make, model, then the years of each programme; every row is a choice. */
function Picker({
  state,
  picking,
  onCar,
  onClose,
}: {
  state: SessionState;
  picking: Picking;
  onCar: (car: Car) => void;
  onClose: () => void;
}) {
  const [asked, setAsked] = useState("");
  const list = useRef<HTMLDivElement>(null);
  const search = useRef<HTMLInputElement>(null);
  const current = (picking === "model" ? state.model?.car : (state.named?.car ?? state.model?.car))?.key;
  useLayoutEffect(() => {
    search.current?.focus({ preventScroll: true });
    // The car that is open stands in the middle of the list; only the list moves.
    const box = list.current;
    const row = box?.querySelector<HTMLElement>('[aria-current="true"]');
    if (!box || !row) return;
    const [a, b] = [row.getBoundingClientRect(), box.getBoundingClientRect()];
    box.scrollTop += a.top + a.height / 2 - (b.top + b.height / 2);
  }, []);
  const cars = state.cars.filter((car) => carFits(car, asked));
  // A model is checked on the car the cable is in: with no battery behind it there is nothing to check (2026-12-22).
  const noCar = picking !== "model" && state.connected && state.model === null && state.supply === "none";
  const label = (car: Car) => `${yearsOf(car)} · ${car.programme}`;
  const firstRow = () => list.current?.querySelector<HTMLElement>(".pickopt");
  return (
    <div
      className="picker"
      id="picker"
      onKeyDown={(event) => {
        if (event.key === "Escape") {
          event.preventDefault();
          onClose();
        }
      }}
    >
      <div className="pickhead">
        <h2 id="pickt">{T("Оберіть модель")}</h2>
        <button className="pickclose" type="button" aria-label={T("Закрити список")} onClick={onClose}>
          ×
        </button>
      </div>
      <input
        className="pickq"
        type="search"
        ref={search}
        value={asked}
        placeholder={T("Пошук: модель, рік, код")}
        aria-label={T("Пошук моделі")}
        autoComplete="off"
        onChange={(event) => setAsked(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === "Enter") {
            event.preventDefault();
            if (cars.length > 0) onCar(cars[0]);
          } else if (event.key === "ArrowDown") {
            event.preventDefault();
            firstRow()?.focus();
          }
        }}
      />
      {noCar ? <p className="picknone">{T("Вставте кабель у діагностичний роз’єм авто: модель перевіряється, коли кабель уже в авто.")}</p> : null}
      <div className="picklist" id="picklist" role="group" aria-labelledby="pickt" ref={list}>
        {(["Jaguar", "Land Rover"] as const).map((make) => {
          const models = [...new Set(cars.filter((car) => car.make === make).map((car) => car.model))];
          return models.length === 0 ? null : (
            <div className="pickmake" key={make}>
              <div className="eyebrow">{make}</div>
              {models.map((model) => (
                <div key={model}>
                  <div className="pickmodel">{model}</div>
                  {cars
                    .filter((car) => car.make === make && car.model === model)
                    .map((car) => (
                      <button
                        className="pickopt"
                        type="button"
                        key={car.key}
                        aria-current={car.key === current ? "true" : undefined}
                        disabled={noCar}
                        onClick={() => onCar(car)}
                      >
                        {label(car)}
                      </button>
                    ))}
                </div>
              ))}
            </div>
          );
        })}
        {cars.length === 0 ? <div className="picknone">{T("Нічого не знайдено.")}</div> : null}
      </div>
    </div>
  );
}

function ModelControls({ state, model, onIgnition, onScenario, onLowBattery, onDisconnect }: SideProps & { model: Model }) {
  const [typed, setTyped] = useState(String(model.scenario));
  useEffect(() => setTyped(String(model.scenario)), [model.scenario]);
  const slow = canBeSlow(state);
  const silent = canBeSilent(state);
  const means = [
    T("0 — справне авто, без кодів"),
    T("1–{n} — різні несправності", { n: slow ? 997 : silent ? 998 : 999 }),
    ...(slow ? [T("998 — блок двигуна відповідає довго")] : []),
    ...(silent ? [T("999 — мовчить лінія {line}", { line: "MS-CAN" })] : []),
  ].join("; ");
  const settle = () => {
    const asked = Number.parseInt(typed, 10);
    if (Number.isInteger(asked)) onScenario(asked);
    setTyped(String(Number.isInteger(asked) ? Math.max(0, Math.min(999, asked)) : model.scenario));
  };
  return (
    <>
      <button className="pickbtn" type="button" aria-pressed={model.ignition} onClick={onIgnition}>
        {T("Запалювання")}
        <span className="track green" aria-hidden="true" />
      </button>
      <div className="pickbtn scenrow">
        <span id="scenlbl">{T("Сценарій")}</span>
        <span className="scen">
          <button type="button" aria-label={T("Попередній сценарій")} disabled={model.scenario <= 0} onClick={() => onScenario(model.scenario - 1)}>
            ‹
          </button>
          <input
            type="number"
            min={0}
            max={999}
            step={1}
            inputMode="numeric"
            value={typed}
            aria-labelledby="scenlbl"
            title={means}
            onChange={(event) => setTyped(event.target.value)}
            onBlur={settle}
            onKeyDown={(event) => {
              if (event.key === "Enter") settle();
            }}
          />
          <button type="button" aria-label={T("Наступний сценарій")} disabled={model.scenario >= 999} onClick={() => onScenario(model.scenario + 1)}>
            ›
          </button>
        </span>
      </div>
      <button className="pickbtn" type="button" aria-pressed={model.lowBattery} onClick={onLowBattery}>
        {T("Низька напруга АКБ")}
        <span className="track" aria-hidden="true" />
      </button>
      <button className="pickbtn" type="button" onClick={onDisconnect}>
        {T("Від’єднати модель")}
      </button>
    </>
  );
}
