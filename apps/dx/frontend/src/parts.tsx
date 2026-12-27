import { Fragment, useRef, useState } from "react";
import { PAGES, type PageId } from "./pages";
import { faultWord } from "./sayings";
import { ANSWER, routeName, type Block, type BlockState, type Fault, type FaultState, type View } from "./view";
import { T } from "./words";

/** What a page may ask of the application. */
export interface Go {
  /** One of the page's own keys leads to another page: over that one a key leads back here. */
  (page: PageId): void;
  /** To the page beside it in the menu's order, as by the menu itself. */
  turn: (page: PageId) => void;
  /** One of the page's own keys leads to another of its lists: the way back is over it, under the name given. */
  within: (label: string, undo: () => void) => void;
  /** The page whose key led to the one open now, and the way back to it; null where the person came by the menu. */
  back: { page: PageId; label: string | null; press: () => void } | null;
}

/**
 * The page's name and the two ways from it. Back: to the page whose key led here, by a key that says so (the owner,
 * 2026-12-27: «очевидного шляху повернення … немає»), and otherwise to the one before it in the menu. On: to the next
 * one in the menu, unless that is the one to go back to.
 */
export function Head({ page, go, children }: { page: PageId; go: Go; children?: React.ReactNode }) {
  const at = PAGES.findIndex((one) => one.id === page);
  const { over, title } = PAGES[at];
  const { back } = go;
  const origin = PAGES.find((one) => one.id === back?.page);
  const before = page === "overview" ? undefined : PAGES[at - 1];
  const after = page === "overview" || PAGES[at + 1] === origin ? undefined : PAGES[at + 1];
  return (
    <div className={back === null ? "head" : "head led"}>
      <div>
        <div className="eyebrow">{T(over)}</div>
        <h2 tabIndex={-1}>{T(title)}</h2>
      </div>
      {before || after || origin || children ? (
        <div className="headbtns">
          {back !== null && origin !== undefined ? (
            <button className="primary" type="button" onClick={back.press}>
              ← {T(back.label ?? origin.back)}
            </button>
          ) : before ? (
            <button className="primary" type="button" onClick={() => go.turn(before.id)}>
              ← {T(before.label)}
            </button>
          ) : null}
          {after ? (
            <button className="primary" type="button" onClick={() => go.turn(after.id)}>
              {T(after.label)} →
            </button>
          ) : null}
          {children}
        </div>
      ) : null}
    </div>
  );
}

/**
 * The session's file where the person chooses, to be sent to us (2026-12-26): the key, and a line over the keys it stands
 * among that says where the file is and that the car's VIN may be in it, before it goes to anyone.
 */
export function SaveFile({ save }: { save: (label: string) => Promise<string | null> }) {
  const [came, setCame] = useState<{ at: string } | "failed" | null>(null);
  const choosing = useRef(false);
  const press = async () => {
    // The place is asked for in the system's own window: one at a time.
    if (choosing.current) return;
    choosing.current = true;
    setCame(null);
    try {
      const at = await save(T("Файл сесії ProwlOne"));
      if (at !== null) setCame({ at });
    } catch {
      setCame("failed");
    }
    choosing.current = false;
  };
  return (
    <>
      <button className="secondary" type="button" onClick={() => void press()}>
        {T("Зберегти файл сесії")}
      </button>
      {came === null ? null : (
        <p className="said" role="status">
          {came === "failed" ? (
            T("Файл не вдалося зберегти. Спробуйте ще раз і виберіть папку «Завантаження».")
          ) : (
            <>
              {T("Збережено: {path}", { path: came.at })} <br />
              {T("У файлі є VIN авто, якщо авто його назвало.")}
            </>
          )}
        </p>
      )}
    </>
  );
}

export const Empty = ({ children }: { children?: React.ReactNode }) => (
  <div className="empty">{children ?? T("З’явиться після перевірки блоків.")}</div>
);

/** Words broken between their parts and never inside one. */
export const Pieces = ({ list }: { list: string[] }) =>
  list.length < 2 ? (
    <>{list.join("")}</>
  ) : (
    <>
      {list.map((piece, at) => (
        <Fragment key={piece}>
          <span>{piece + (at < list.length - 1 ? " ·" : "")}</span>{" "}
        </Fragment>
      ))}
    </>
  );

/** A tile of a page's row: its caption, its figure, its words. */
export function Stat({ label, value, words, tone }: { label: string; value: string | number; words: string[]; tone?: string }) {
  const shown = String(value);
  return (
    <div className="stat">
      <div className="eyebrow">{T(label)}</div>
      <strong className={(shown === "—" ? "muted" : tone) || undefined}>{shown}</strong>
      <small>
        <Pieces list={words} />
      </small>
    </div>
  );
}

const LEGEND: readonly BlockState[] = [
  "ok",
  "codes",
  "okout",
  "mute",
  "must",
  "in",
  "bus",
  "fail",
  "out",
  "unk",
  "unseen",
  "gate",
  "notread",
  "now",
  "pending",
];
const capital = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);

/** The states this car shows now, in the words of the drawing; `inside` is the copy at the end of a list in a low window. */
export function Legend({ view, inside }: { view: View; inside?: boolean }) {
  const there = new Set(view.blocks.map((block) => block.state));
  return (
    <div className={inside ? "legend in" : "legend"}>
      {LEGEND.filter((state) => there.has(state)).map((state) => (
        <span key={state}>
          <i className={`sw node st-${state}`} aria-hidden="true">
            <i className="ndot" />
          </i>
          {capital(T(ANSWER[state], { line: view.quiet.map(routeName).join(", ") }))}
        </span>
      ))}
    </div>
  );
}

const STATE_TONE: Record<FaultState, string> = { active: "amber", stored: "muted", historic: "muted" };

export const FaultPill = ({ state }: { state: FaultState }) => <span className={`pill ${STATE_TONE[state]}`}>{faultWord(state)}</span>;

/** A code in a narrow list, under its block's name where the list holds several. */
export const FaultCard = ({ fault, block }: { fault: Fault; block?: Block }) => (
  <div className="fault">
    {block ? (
      <div className="fmod">
        {fault.block} · <small>{block.name}</small>
      </div>
    ) : null}
    <div className="frow">
      <span className="code">{fault.code}</span>
      <FaultPill state={fault.state} />
    </div>
    <div className="desc">{fault.text}</div>
  </div>
);

