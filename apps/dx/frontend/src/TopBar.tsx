import { useEffect, useRef, useState, useSyncExternalStore } from "react";
import { changeLook, storedLook } from "../../../look/day";
import { cableWord } from "./asks";
import { carName, yearsOf } from "./cars";
import { CloudMark, Sun } from "./icons";
import { internet, onInternet } from "./net";
import { troubleOf, type Model } from "./model";
import { Sign } from "./parts";
import { voltsText } from "./sayings";
import { LISTEN_SECONDS, type SessionState } from "./session";
import { show } from "./show/show";
import { lowBattery, LOW_VOLTS, routeName, type View } from "./view";
import { day, dayShort, decimal, language, LANGUAGES, small, T, type Language } from "./words";

export function TopBar({ state, view, onLanguage }: { state: SessionState; view: View | null; onLanguage: (language: Language) => void }) {
  const { stage, named, model, connected } = state;
  const car = named?.car ?? model?.car ?? null;
  const says =
    stage === 3 && state.readAt !== null
      ? ` · ${T("прочитано {date}", { date: day(state.readAt) })}`
      : state.doing === "engine"
        ? ` · ${T("двигун ще не вибрано")}`
        : stage === 2 && view !== null && state.survey !== null
          ? ` · ${T("перевірка {i} з {n}", { i: view.asked, n: view.known })}`
          : "";
  return (
    <header className="top">
      <div>
        <h1>{T("Діагностична сесія")}</h1>
        <div className="sub">
          {car === null
            ? T("Авто ще не впізнано")
            : `${carName(car)} · ${stage >= 2 && named?.decoded?.modelYear != null ? named.year : yearsOf(car)} · ${car.programme}${says}`}
        </div>
      </div>
      <div className="status">
        <span>
          <i className={connected ? "dot" : "dot off"} />
          {model === null ? T("Кабель") : T("Модель")}{" "}
          <b>{model !== null ? T(connected ? "під’єднано" : "під’єднується") : cableWord(state)}</b>
        </span>
        <span>
          {T("Запалювання")} <b>{ignitionWord(state)}</b>
        </span>
        <span>
          {T("АКБ")} <b>{voltsText(state.volts.at(-1))}</b>
        </span>
        <Online until={state.data.state === "ready" ? state.dataUntil : null} />
        <DaySwitch />
        <LanguageSwitch onLanguage={onLanguage} />
      </div>
    </header>
  );
}

/**
 * What the car says of its ignition (ADR-0063): a car that does not say, or is not at the other end now, has none of it told.
 * The model's is as the person switched it, where its blocks have no word for it.
 */
function ignitionWord({ connected, model, stage, ignition }: SessionState): string {
  if (!connected || (model === null && ignition === null)) return "—";
  if (ignition === "ACCESSORY") return T("не повністю");
  const isOn = ignition === null ? stage >= 2 || model?.ignition === true : ignition !== "OFF";
  return T(isOn ? "увімкнено" : "вимкнено");
}

/**
 * Whether the internet is there, beside what the cable says (the owner, 2026-12-26). A sign and not a key: the data are
 * renewed without being asked for, and the car is checked with the ones on this computer.
 */
function Online({ until }: { until: string | null }) {
  const net = useSyncExternalStore(onInternet, internet);
  const word = net === "on" ? T("онлайн") : T("офлайн");
  const says = [
    net === "on" ? T("Інтернет є.") : net === "off" ? T("Інтернету немає.") : T("Сервер ProwlOne не відповідає."),
    // Noon, so that no time zone makes another day of it.
    ...(until === null ? [] : [T("Дані на цьому комп’ютері діють до {date}.", { date: dayShort(new Date(`${until}T12:00:00`)) })]),
  ].join(" ");
  return (
    <span className="internet" role="img" aria-label={`${word}. ${says}`} title={says}>
      <CloudMark off={net !== "on"} /> <b>{word}</b>
    </span>
  );
}

function DaySwitch() {
  const [look, setLook] = useState(storedLook);
  const name = T("Денний вигляд, для яскравого світла");
  return (
    <Sign
      className="day-switch"
      says={name}
      aria-pressed={look === "day"}
      onClick={() => {
        const next = look === "day" ? "night" : "day";
        changeLook(next, () => setLook(next));
      }}
    >
      <Sun />
    </Sign>
  );
}

function LanguageSwitch({ onLanguage }: { onLanguage: (language: Language) => void }) {
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLSpanElement>(null);
  const button = useRef<HTMLButtonElement>(null);
  const current = LANGUAGES.find((one) => one.id === language()) ?? LANGUAGES[0];
  useEffect(() => {
    if (!open) return;
    box.current?.querySelector<HTMLElement>('[aria-current="true"]')?.focus();
    const outside = (event: Event) => {
      if (!(event.target instanceof Node) || !box.current?.contains(event.target)) setOpen(false);
    };
    document.addEventListener("pointerdown", outside);
    return () => document.removeEventListener("pointerdown", outside);
  }, [open]);
  return (
    <span
      className="langwrap"
      ref={box}
      onKeyDown={(event) => {
        if (!open || event.key !== "Escape") return;
        event.preventDefault();
        setOpen(false);
        button.current?.focus();
      }}
    >
      <button
        className="langbtn"
        type="button"
        ref={button}
        aria-haspopup="true"
        aria-expanded={open}
        aria-label={T("Мова: {name}", { name: current.name })}
        onClick={() => setOpen(!open)}
      >
        {current.short} <span aria-hidden="true">▾</span>
      </button>
      {open ? (
        <span className="langmenu" role="group" aria-label={T("Мова")}>
          {LANGUAGES.map((one) => (
            <button
              key={one.id}
              type="button"
              lang={one.id}
              aria-current={one.id === current.id ? "true" : undefined}
              onClick={() => {
                onLanguage(one.id);
                setOpen(false);
                button.current?.focus();
              }}
            >
              {one.name}
            </button>
          ))}
        </span>
      ) : null}
    </span>
  );
}

/** Whose car this is not, and what is wrong with it: over every page, and in its report. */
export const ModelPlate = ({ model }: { model: Model }) => (
  <>
    <b>{show() === null ? T("Цифрова модель") : T("Показ у браузері: цифрова модель")}</b> — {T("не ваше авто")} · {small(troubleOf(model))}
  </>
);

/** What stands over every page: whose car this is not, a low battery, a line that is silent. */
export function Plates({
  state,
  view,
  onRecheck,
  onModel,
  onWhat,
}: {
  state: SessionState;
  view: View | null;
  onRecheck?: () => void;
  onModel: () => void;
  /** What a digital model is at all. */
  onWhat: (by: HTMLElement) => void;
}) {
  const low = lowBattery(state.volts);
  const quiet = view !== null && state.stage === 3 ? state.quiet : [];
  const model = state.connected ? state.model : null;
  // What was read is looked at while its car is not in hand: the cable out of it, or another car on it.
  const away = state.model === null && state.stage === 3 && !state.here;
  const isPartlyOn = state.ignition === "ACCESSORY";
  if (model === null && low === null && quiet.length === 0 && !away && !state.saveFailed && !isPartlyOn) return null;
  return (
    <div className="plates" id="plates">
      {state.saveFailed ? (
        <div className="plate battwarn" role="status">
          {T("Сесію не вдалося зберегти на цьому комп’ютері. ProwlOne DX спробує знову після наступної дії.")}
        </div>
      ) : null}
      {away ? (
        <div className="plate battwarn" role="status">
          {!state.connected || state.supply === "none" ? (
            T("Кабель не в авто: прочитане лишається для перегляду. Стерти коди, запустити процедуру чи прочитати блоки можна, коли кабель знову буде в авто.")
          ) : (
            <>
              {T("Авто на кабелі ще не впізнане як прочитане. Щоб працювати з ним, перевірте його ще раз.")}{" "}
              {onRecheck !== undefined ? (
                <button className="secondary" type="button" onClick={onRecheck}>
                  {T("Перевірити ще раз")}
                </button>
              ) : null}
            </>
          )}
        </div>
      ) : null}
      {model !== null ? (
        <div className="plate keyed">
          <span role="status">
            <ModelPlate model={model} />
          </span>
          <button type="button" onClick={(event) => onWhat(event.currentTarget)}>
            {T("Що це?")}
          </button>
          <button type="button" onClick={onModel}>
            {T("Змінити")}
          </button>
        </div>
      ) : null}
      {low !== null ? (
        <div className="plate battwarn" role="status">
          {T("Низька напруга акумулятора: опустилася до {volts} В, нижче {limit} В. Підключіть зовнішнє живлення, перш ніж читати блоки.", {
            volts: decimal(low.toFixed(1)),
            limit: decimal(LOW_VOLTS.toFixed(1)),
          })}
        </div>
      ) : null}
      {isPartlyOn ? (
        <div className="plate battwarn" role="status">
          {T("Запалювання ввімкнено не повністю: частина блоків може мовчати або відмовляти. Увімкніть його повністю й перевірте авто ще раз.")}
        </div>
      ) : null}
      {quiet.length > 0 ? (
        <div className="plate battwarn" role="status">
          {quiet
            .map(({ route, asked, heard }) =>
              heard !== null && heard.frames > 0
                ? T("Лінія {line}: не відповів жоден блок із {n}, хоча розмова на ній чутна. Перевірте, чи щільно вставлено кабель, і ввімкніть запалювання ще раз.", {
                    line: routeName(route),
                    n: asked,
                  })
                : T("Лінія {line} мовчить: не відповів жоден блок із {n}, за {s} с на ній нічого не чути. Перевірте, чи щільно вставлено кабель, і ввімкніть запалювання ще раз.", {
                    line: routeName(route),
                    n: asked,
                    s: LISTEN_SECONDS,
                  }),
            )
            .join(" ")}
        </div>
      ) : null}
    </div>
  );
}
