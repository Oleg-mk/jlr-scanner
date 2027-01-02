import { CauseLines } from "./CauseLines";
import { nameOfPlace } from "./pages";
import { Stat, type Go } from "./parts";
import type { Fact, MarkId, Order, Tile } from "./trialView";
import { T } from "./words";

/** What the pages of the checks made with the car in hand share: the marks, the numbers of this moment, and the quarter that says what to do. */

const SHAPES: Record<MarkId, readonly [tone: string, path: string]> = {
  GOOD: ["good", "M6 12.5l4 4 8-9"],
  WARN: ["warn", "M12 6.5v6.5M12 17h.01"],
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

/** The numbers of this moment, a tile for each: they keep their places and their height while the check goes on. */
export const Tiles = ({ tiles }: { tiles: readonly Tile[] }) => (
  <div className="stats steady brief">
    {tiles.map(({ title, figure, words, isWord, mark, isNow }) => (
      <Stat key={title} label={title} value={figure} words={[words]} tone={isWord ? "word" : undefined} fits={mark == null ? null : mark === "GOOD"} now={isNow} />
    ))}
  </div>
);

/** What stands under a page's numbers, one beside the other. */
export const Facts = ({ facts }: { facts: readonly Fact[] }) => (
  <div className="gbfacts">
    {facts.map(({ mark, words, note }) => (
      <div key={words}>
        <Mark mark={mark} words={null} />
        <p>
          {words}
          {note === null ? null : <small>{note}</small>}
        </p>
      </div>
    ))}
  </div>
);

/** What a block writes down, where there is nothing of it to show. */
export const WouldBe = ({ title, lines }: { title: string; lines: readonly string[] }) => (
  <section className="crwould">
    <h4>{title}</h4>
    <ul>
      {lines.map((words) => (
        <li key={words}>
          <Mark mark="WAITING" words={null} />
          <span>{words}</span>
        </li>
      ))}
    </ul>
  </section>
);

export interface QuarterProps {
  order: Order;
  go: Go;
  isGoing: boolean;
  /** The car is in hand: the check can be made anew. */
  isReady: boolean;
  onBegin: () => void;
  /** Where one of its steps begins something of its own. */
  onStart?: () => void;
  /** None where it is over by itself in a moment, and is not stopped. */
  onStop?: () => void;
  /** Where one of its steps asks for the report. */
  onReport?: (opener: HTMLElement) => void;
  /** Keys that choose what the words under them are of. */
  choice?: React.ReactNode;
  children?: React.ReactNode;
}

/** The quarter beside the page's own panels: what to do now or what came of it, and the key that ends the check or begins it anew. */
export function Quarter({ order, go, isGoing, isReady, onBegin, onStart, onStop, onReport, choice, children }: QuarterProps) {
  return (
    <div className="panel rtpanel spdo">
      <div className="panelhead">
        <h3>{order.head}</h3>
        {isGoing && onStop !== undefined ? (
          <button className="lvrunbtn" type="button" onClick={onStop}>
            {T("Зупинити")}
          </button>
        ) : (
          <button className="lvrunbtn" type="button" onClick={onBegin} disabled={!isReady || isGoing}>
            {T("Повторити")}
          </button>
        )}
      </div>
      {order.big === null ? null : (
        <p className={order.now === null ? "spbig" : "spbig held"} role="status">
          {order.big}
        </p>
      )}
      {choice}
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
        const goals = [one.page, one.also].filter((goal) => goal != null);
        const { rest, start } = one;
        const hasReport = one.hasReport === true || one.hasReport === "BRIEF";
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
            <CauseLines causes={one.causes ?? []}>
              {rest === undefined ? null : (
                <button className="tilelink" type="button" onClick={() => go(rest.page)}>
                  {rest.words}
                </button>
              )}
            </CauseLines>
            {goals.length === 0 && !hasReport && start === undefined ? null : (
              <div className="spkeys">
                {start === undefined || onStart === undefined ? null : (
                  <button className={start.isMain ? "primary" : "secondary"} type="button" onClick={onStart} disabled={!isReady && start.isHere !== true}>
                    {start.words}
                  </button>
                )}
                {!hasReport || onReport === undefined ? null : (
                  <button className="secondary" type="button" aria-label={T("Звіт перевірки")} onClick={(event) => onReport(event.currentTarget)}>
                    {one.hasReport === "BRIEF" ? T("Звіт") : T("Звіт перевірки")}
                  </button>
                )}
                {goals.map((goal) => (
                  <button className="secondary" type="button" onClick={() => go(goal)} key={goal}>
                    {nameOfPlace(goal)}
                  </button>
                ))}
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
