import { CarAbove } from "./CarAbove";
import { isTwoSeater } from "./cars";
import type { Crash } from "./contracts.generated";
import { isGoing } from "./course";
import {
  beltsText,
  chartOf,
  chosenOf,
  crashesOf,
  factsOfCrashes,
  firedText,
  forceText,
  orderOfCrashes,
  partName,
  recordKeys,
  sideText,
  tilesOfCrashes,
  wouldText,
  type Chart,
  type Strip,
} from "./crashView";
import { Head, Stat, type Go } from "./parts";
import type { SessionState } from "./session";
import { Facts, Mark, Quarter } from "./Trial";
import { T, whole } from "./words";

export interface CrashesProps {
  state: SessionState;
  go: Go;
  /** The page's two views to choose between: they stand in the head of this one as in the other's. */
  views: React.ReactNode;
  /** Which of the hits is looked at; the last one till another is pressed. */
  at: number | null;
  onAt: (at: number) => void;
  onBegin: () => void;
  onReport: (opener: HTMLElement) => void;
}

/**
 * «Аварії», the other view of the mileage's page (ADR-0060, the owner's «Так, будуємо» of 2026-12-30): what the airbags'
 * block has written down of the hits it lived through. The five seconds before, the car from above, what went off and when,
 * and beside them what it means. SDD hands the same record on to the maker and tells the person nothing of it. Everything
 * has its place from the first moment of the reading, and none of it moves when the record comes.
 */
export function Crashes({ state, go, views, at, onAt, onBegin, onReport }: CrashesProps) {
  const seen = state.crashes;
  const crashes = crashesOf(seen);
  const crash = chosenOf(crashes, at);
  const driver = seen === null || seen === "failed" ? null : seen.told.driver;
  const isNoted = crash !== undefined && driver === null;
  return (
    <>
      <Head page="mileage" go={go} />
      <div className="stats paired">
        {tilesOfCrashes(seen, at).map(({ title, figure, words }) => (
          <Stat key={title} label={title} value={figure} words={[words]} />
        ))}
      </div>
      <div className="split rtsplit crsplit">
        <div className="panel gbpanel crpanel">
          <div className="panelhead">
            <h3>{T("Запис про аварію")}</h3>
            {views}
          </div>
          <div className="crview">
            {crash === undefined ? <WouldBe title={wouldText(seen)} /> : <Before crash={crash} />}
            <section className={isNoted ? "crafter noted" : "crafter"}>
              <h4>
                {crash === undefined ? T("Подушки й паски авто") : sideText(crash)}
                {crash === undefined ? null : <small>{forceText(crash)}</small>}
              </h4>
              <div className="crfig">
                <CarAbove crash={crash} driver={driver} isTwoSeater={state.named !== null && isTwoSeater(state.named.car)} />
              </div>
              {isNoted ? <p className="crside">{T("Бік водія невідомий, тому намальовано не все.")}</p> : null}
            </section>
            <Fired crash={crash} nothing={firedText(seen, crash)} />
          </div>
          <Facts facts={factsOfCrashes(seen)} />
        </div>
        <Quarter
          order={orderOfCrashes(seen)}
          go={go}
          isGoing={seen === null || isGoing(seen)}
          isReady={state.connected && state.here}
          onBegin={onBegin}
          onReport={onReport}
          choice={
            crashes.length < 2 ? null : (
              <div className="crtwo" role="group" aria-label={T("Яку аварію показати")}>
                {recordKeys(seen).map(({ name, note }, one) => (
                  <button className="secondary" type="button" aria-pressed={crashes[one] === crash} onClick={() => onAt(one)} key={one}>
                    {name}
                    <small>{note}</small>
                  </button>
                ))}
              </div>
            )
          }
        />
      </div>
    </>
  );
}

/** What a block writes down of a hit, where there is none to show. */
const WouldBe = ({ title }: { title: string }) => (
  <section className="crwould">
    <h4>{title}</h4>
    <ul>
      {[
        T("Швидкість, газ і гальмо за п’ять секунд до удару"),
        T("Силу удару і з якого він боку"),
        T("Які подушки й паски спрацювали"),
        T("Хто був пристебнутий"),
      ].map((words) => (
        <li key={words}>
          <Mark mark="WAITING" words={null} />
          <span>{words}</span>
        </li>
      ))}
    </ul>
  </section>
);

/** The seconds before it: the speed as a line, and under it the two pedals. */
function Before({ crash }: { crash: Crash }) {
  const chart = chartOf(crash);
  return (
    <section className="crbefore">
      <h4>
        {T("П’ять секунд до удару")}
        <small>{T("швидкість, км/год")}</small>
      </h4>
      {chart === null ? <p>{T("Запис не каже, що було перед ударом.")}</p> : <Drive chart={chart} />}
    </section>
  );
}

const percent = (place: number): string => `${Number(place.toFixed(2))}%`;
/** A figure stands over its moment or under it, and within the chart: 33 px are a figure and its distance from the line. */
const besides = (y: number, isOver: boolean): string => (isOver ? `max(34px, ${percent(y)})` : `min(100% - 34px, ${percent(y)})`);

function Drive({ chart }: { chart: Chart }) {
  const { top, lines, figures, gas, brake, marks, words } = chart;
  return (
    <div className="crchart" role="img" aria-label={words}>
      <div className="cry">
        {[0, 50, 100].map((part) => (
          <i style={{ bottom: percent(part) }} key={part}>
            {whole((top * part) / 100)}
          </i>
        ))}
      </div>
      <div className="crarea">
        <svg viewBox="0 0 100 100" preserveAspectRatio="none">
          <g className="grid">
            {marks.slice(1, -1).map(({ x }) => (
              <path d={`M${x} 0V100`} key={x} />
            ))}
            <path d="M0 50H100" />
          </g>
          {lines.map((dots) => {
            const line = dots.map(({ x, y }) => `${x} ${y}`).join("L");
            return (
              <g key={dots[0].x}>
                <path className="under" d={`M${dots[0].x} 100L${line}L${dots[dots.length - 1].x} 100Z`} />
                <path className="speed" d={`M${line}`} />
              </g>
            );
          })}
        </svg>
        {lines.flat().map(({ x, y }) => (
          <b className="crdot" style={{ left: percent(x), top: percent(y) }} key={x} />
        ))}
        {figures.map(({ x, y, speed, isOver, isLast }) => (
          <span
            className={["crval", isLast ? "last" : "", isOver ? "over" : ""].filter(Boolean).join(" ")}
            style={{ [isLast ? "right" : "left"]: percent(isLast ? 100 - x : x), top: besides(y, isOver) }}
            key={x}
          >
            {whole(speed)}
          </span>
        ))}
      </div>
      <Pedal name={T("газ")} strips={gas} />
      <Pedal name={T("гальмо")} strips={brake} isBrake />
      <div className="crx">
        {marks.map(({ x, words: mark }) => (
          <i className={x <= 0 ? "first" : x >= 100 ? "last" : undefined} style={{ left: percent(x) }} key={x}>
            {mark}
          </i>
        ))}
      </div>
    </div>
  );
}

const Pedal = ({ name, strips, isBrake }: { name: string; strips: readonly Strip[] | null; isBrake?: boolean }) => (
  <>
    <span className="crlab">{name}</span>
    <div className={isBrake ? "crbar full" : "crbar"}>
      {strips === null ? <em>{T("не вказано")}</em> : strips.map(({ x, width, height }) => <i style={{ left: percent(x), width: percent(width), height: percent(height) }} key={x} />)}
    </div>
  </>
);

/** What went off, in the order of time, by the numbers it has on the car. */
function Fired({ crash, nothing }: { crash: Crash | undefined; nothing: string }) {
  const fired = crash?.fired ?? [];
  const belts = crash === undefined ? "" : beltsText(crash);
  return (
    <section className="crfired">
      <h4>
        {T("Що спрацювало")}
        {fired.length === 0 ? null : <small>{T("мілісекунди від початку удару")}</small>}
        {belts === "" ? null : <span className="crbelts">{belts}</span>}
      </h4>
      {fired.length === 0 ? (
        <p>{nothing}</p>
      ) : (
        <ol>
          {fired.map(({ part, after }, order) => (
            <li key={part}>
              <b>{order + 1}</b>
              <span>{partName(part)}</span>
              <em>
                {whole(after)}
                <small>{` ${T("мс")}`}</small>
              </em>
            </li>
          ))}
        </ol>
      )}
    </section>
  );
}
