import { useLayoutEffect, useRef, useState } from "react";
import emblem from "../../../look/brand/prowlone-dx-corner.webp";
import emblemTwice from "../../../look/brand/prowlone-dx-corner-2x.webp";
import { carFits, carName, pictureOf, yearsOf, type Car } from "./cars";
import { Lock, PageIcon } from "./icons";
import { CHECKS, MODEL, WORKSPACE, type PageId, type PageName } from "./pages";
import { Sign } from "./parts";
import type { SessionState } from "./session";
import { show } from "./show/show";
import { BUILT, VERSION } from "./version";
import type { View } from "./view";
import { dayShort, language, T } from "./words";

export interface SideProps {
  state: SessionState;
  view: View | null;
  page: PageId;
  /** A page that has nothing to show yet: a press on it says what is to be done first (2026-12-27). */
  isClosed: (page: PageId) => boolean;
  onPage: (page: PageId) => void;
  /** The list of models is open, for the car on the cable. */
  picking: boolean;
  onPicking: (picking: boolean) => void;
  onCar: (car: Car) => void;
  /** To the digital model's page: where no car is on the cable, a model is chosen there. */
  onModel: () => void;
  onPro: (opener: HTMLElement) => void;
}

export function Side(props: SideProps) {
  const { state, view, page, isClosed, onPage, picking, onPicking, onModel, onPro } = props;
  const middle = useRef<HTMLDivElement>(null);
  const opener = useRef<HTMLElement | null>(null);
  const close = () => {
    onPicking(false);
    opener.current?.focus();
  };
  const rows = { page, view, isClosed, onPage };
  return (
    <aside className="side">
      <div className="sidetop">
        <div className="brand">
          <img className="emblem" src={emblem} srcSet={`${emblem} 1x, ${emblemTwice} 2x`} width={64} height={48} alt="" aria-hidden="true" />
          <div>
            <strong>
              ProwlOne<b>DX</b>
              <span className={state.isPro ? "ed pro" : "ed"}>{state.isPro ? "PRO" : "FREE"}</span>
            </strong>
            <small>ENGINEERED TO DISCOVER</small>
          </div>
        </div>
        <div className="carslot">
          <CarSlot
            state={state}
            open={picking}
            onOpen={(button) => {
              opener.current = button;
              onPicking(!picking);
            }}
            onModel={onModel}
          />
        </div>
      </div>
      <div className="sidemid" ref={middle}>
        {picking ? (
          <Picker state={state} onCar={props.onCar} onClose={close} />
        ) : (
          <div className="sidemenu">
            <Menu title={T("Робочий простір")} pages={WORKSPACE} {...rows} />
            <Menu title={T("Перевірки")} pages={CHECKS} {...rows} />
          </div>
        )}
      </div>
      <div className="sidebottom">
        <Pages title={T("Без авто")} pages={[MODEL]} {...rows} />
        <div className="sidefoot">
          {show() !== null ? (
            <span className="footkeys">
              <a className="primary" href={`/${language()}/download`}>
                {T("Завантажити")}
              </a>
              <a className="secondary" href={`/${language()}`}>
                {T("На сайт")}
              </a>
            </span>
          ) : state.isPro ? null : (
            <button className="primary" type="button" onClick={(event) => onPro(event.currentTarget)}>
              {T("Перейти на Pro")}
            </button>
          )}
          <div>{T("ProwlOne DX · Незалежний діагностичний інтерфейс")}</div>
          <small className="build">{`${T("Версія {n}", { n: VERSION })} · ${dayShort(BUILT)}`}</small>
        </div>
      </div>
    </aside>
  );
}

interface Rows {
  title: string;
  pages: readonly PageName[];
  page: PageId;
  view: View | null;
  isClosed: (page: PageId) => boolean;
  onPage: (page: PageId) => void;
}

const Menu = (props: Rows) => (
  <div>
    <div className="eyebrow navlabel">{props.title}</div>
    <Pages {...props} />
  </div>
);

const Pages = ({ title, pages, page, view, isClosed, onPage }: Rows) => (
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
);

/**
 * The car of the session, or the way to choose one: from the list where a cable is in the computer, for the car on it; and
 * where there is none, or a digital model is in its place, on the digital model's page.
 */
function CarSlot({
  state,
  open,
  onOpen,
  onModel,
}: {
  state: SessionState;
  open: boolean;
  onOpen: (button: HTMLElement) => void;
  onModel: () => void;
}) {
  const car = state.named?.car ?? state.model?.car ?? null;
  const listed = state.connected && state.model === null;
  const leads = listed
    ? { "aria-expanded": open, "aria-controls": "picker", onClick: (event: React.MouseEvent<HTMLElement>) => onOpen(event.currentTarget) }
    : { onClick: onModel };
  if (car === null) {
    return (
      <button className="pickbtn" type="button" disabled={state.cars.length === 0} {...leads}>
        {T("Вибрати модель")}
        <span aria-hidden="true">{listed ? "▾" : "→"}</span>
      </button>
    );
  }
  const year = state.named?.year ?? car.from;
  const picture = pictureOf(car, year);
  return (
    <button className="carcard" type="button" {...leads}>
      {picture === null ? <span /> : <img src={picture} alt="" width={960} height={469} />}
      <span>
        <span className="cname">{carName(car)}</span>
        {/* A year the car's own number gave; else the model's years: one of them is not said as the car's (2026-12-22). */}
        <span className="cmeta">{`${state.stage >= 2 && state.named?.decoded?.modelYear != null ? year : yearsOf(car)} · ${car.programme}`}</span>
        <span className="change">{T("змінити")}</span>
      </span>
    </button>
  );
}

/** The list: make, model, then the years of each programme; every row is a choice. */
function Picker({ state, onCar, onClose }: { state: SessionState; onCar: (car: Car) => void; onClose: () => void }) {
  const [asked, setAsked] = useState("");
  const list = useRef<HTMLDivElement>(null);
  const search = useRef<HTMLInputElement>(null);
  const current = state.named?.car.key;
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
  const noCar = state.supply === "none";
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
        <Sign className="pickclose" says={T("Закрити список")} onClick={onClose}>
          ×
        </Sign>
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
