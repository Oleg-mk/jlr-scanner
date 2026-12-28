import { CauseLines } from "./CauseLines";
import { PAGES } from "./pages";
import type { Go } from "./parts";
import type { MarkId, Order } from "./trialView";
import { T } from "./words";

/** What the pages of the checks made with the car in hand share: the marks, and the quarter that says what to do. */

const SHAPES: Record<MarkId, readonly [tone: string, path: string]> = {
  GOOD: ["good", "M6 12.5l4 4 8-9"],
  BAD: ["bad", "M7 7l10 10M17 7L7 17"],
  LEARNING: ["wait dots", "M7.4 12h.01M12 12h.01M16.6 12h.01"],
  NEXT: ["next", "M6 12h11M12.5 7.5 17 12l-4.5 4.5"],
  WAITING: ["wait", "M8 12h8"],
  SILENT: ["wait", "M8 12h8"],
};

/** `words` are what the mark says to one who does not see it. */
export function Mark({ mark, words }: { mark: MarkId; words: string | null }) {
  const [tone, path] = SHAPES[mark];
  return (
    <span className={`spmark ${tone}`}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d={path} />
      </svg>
      {words === null ? null : <span className="sr">{words}</span>}
    </span>
  );
}

export interface QuarterProps {
  order: Order;
  go: Go;
  isGoing: boolean;
  /** The car is in hand: the check can be made anew. */
  isReady: boolean;
  onBegin: () => void;
  onStop: () => void;
  /** Where one of its steps asks for the report. */
  onReport?: (opener: HTMLElement) => void;
  children?: React.ReactNode;
}

/** The quarter beside the page's own panels: what to do now or what came of it, and the key that ends the check or begins it anew. */
export function Quarter({ order, go, isGoing, isReady, onBegin, onStop, onReport, children }: QuarterProps) {
  return (
    <div className="panel rtpanel spdo">
      <div className="panelhead">
        <h3>{order.head}</h3>
        {isGoing ? (
          <button className="lvrunbtn" type="button" onClick={onStop}>
            {T("Зупинити")}
          </button>
        ) : (
          <button className="lvrunbtn" type="button" onClick={onBegin} disabled={!isReady}>
            {T("Повторити")}
          </button>
        )}
      </div>
      {order.big === null ? null : (
        <p className="spbig" role="status">
          {order.big}
        </p>
      )}
      {order.text === null ? null : <p className="mlsay">{order.text}</p>}
      {order.now === null ? null : (
        <div className={order.now.mark === "BAD" ? "spnow bad" : "spnow"} role="status">
          <Mark mark={order.now.mark} words={null} />
          <p>
            <b>{order.now.title}</b>
            <small>{order.now.text}</small>
          </p>
        </div>
      )}
      {order.facts.length === 0 ? null : (
        <dl className="bfacts">
          {order.facts.map(([name, value]) => (
            <div key={name}>
              <dt>{name}</dt>
              <dd>{value}</dd>
            </div>
          ))}
        </dl>
      )}
      {order.todo.map((one, at) => {
        const page = PAGES.find((each) => each.id === one.page);
        return (
          <div className="sptodo" key={one.title ?? at}>
            {one.title === null ? null : <h4>{one.title}</h4>}
            {one.text === null ? null : <p>{one.text}</p>}
            {one.steps.length === 0 ? null : (
              <ol className="steps">
                {one.steps.map((step) => (
                  <li key={step}>{step}</li>
                ))}
              </ol>
            )}
            <CauseLines causes={one.causes ?? []} />
            {page === undefined && one.hasReport !== true ? null : (
              <div className="spkeys">
                {one.hasReport !== true || onReport === undefined ? null : (
                  <button className="secondary" type="button" onClick={(event) => onReport(event.currentTarget)}>
                    {T("Звіт перевірки")}
                  </button>
                )}
                {page === undefined ? null : (
                  <button className="secondary" type="button" onClick={() => go(page.id)}>
                    {T(page.label)}
                  </button>
                )}
              </div>
            )}
          </div>
        );
      })}
      {order.foot === null ? null : <p className="mlmore">{order.foot}</p>}
      {children}
    </div>
  );
}
