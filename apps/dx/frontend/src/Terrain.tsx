import { useId } from "react";
import { isGoing } from "./course";
import { goneOf } from "./mileageTable";
import { Head, Stat, type Go } from "./parts";
import type { SessionState } from "./session";
import { Soil } from "./Soil";
import { factsOfTerrain, orderOfTerrain, tilesOfTerrain, wayOf, type Ground, type Way } from "./terrainView";
import { Facts, Quarter, WouldBe } from "./Trial";
import type { View } from "./view";
import { T } from "./words";

export interface TerrainProps {
  state: SessionState;
  view: View;
  go: Go;
  /** The page's views to choose between: they stand in the head of this one as in the others'. */
  views: React.ReactNode;
  onBegin: () => void;
  onReport: (opener: HTMLElement) => void;
  /** To the mileage by every block, the first of the page's views. */
  onMileage: () => void;
}

/**
 * «Бездоріжжя», the fourth view of what the car remembers (ADR-0068, the owner's «Так, будуємо» of 2027-01-02): the whole way as
 * one bar, and the last of it, driven off the road, enlarged ground by ground. SDD shows the same counters as a list of numbers.
 */
export function Terrain({ state, view, go, views, onBegin, onReport, onMileage }: TerrainProps) {
  const { terrain: seen, model, saveFailed } = state;
  const gone = goneOf(view, state.mileage);
  const way = wayOf(seen, gone);
  return (
    <>
      <Head page="mileage" go={go} />
      <div className="stats paired">
        {tilesOfTerrain(seen, gone).map(({ title, figure, words }) => (
          <Stat key={title} label={title} value={figure} words={[words]} />
        ))}
      </div>
      <div className="split rtsplit crsplit">
        <div className="panel gbpanel crpanel">
          <div className="panelhead">
            <h3>{T("Режими їзди")}</h3>
            {views}
          </div>
          {way === null ? (
            <div className="trview">
              <WouldBe
                title={T("Що рахує цей блок")}
                lines={[
                  T("Скільки кілометрів авто проїхало в кожному режимі"),
                  T("Скільки годин на це пішло"),
                  T("Окремо: трава, гравій і сніг; багнюка; пісок; каміння, якщо такий режим є"),
                ]}
              />
            </div>
          ) : (
            <div className="trview">
              <WholeWay way={way} />
              <OffTheRoad way={way} />
            </div>
          )}
          <Facts facts={factsOfTerrain(seen, gone)} />
        </div>
        <Quarter
          order={orderOfTerrain(seen, gone, model === null && !saveFailed)}
          go={go}
          isGoing={seen === null || isGoing(seen)}
          isReady={state.connected && state.here}
          onBegin={onBegin}
          onStart={onMileage}
          onReport={onReport}
        />
      </div>
    </>
  );
}

const percent = (place: number): string => `${place.toFixed(2)}%`;
/** What is driven off the road is seen on the bar however little of the way it is. */
const LEAST = 0.35;
const offOf = ({ parts, isOff }: Way): number => (isOff ? Math.max(LEAST, parts.at(-1)?.share ?? 0) : 0);

function WholeWay({ way }: { way: Way }) {
  const { parts, panel, isOff } = way;
  return (
    <div className="trway">
      <ul className="trnames">
        {parts.map(({ kind, name, km, note }) => (
          <li className={kind} key={kind}>
            <span>
              <i className={`trkey ${kind}`} aria-hidden="true" />
              {name}
            </span>
            <b>{km}</b>
            <small>{note}</small>
          </li>
        ))}
      </ul>
      <div className="trbar" aria-hidden="true">
        {parts
          .filter(({ kind, share }) => share > 0 || (kind === "off" && isOff))
          .map(({ kind, share }) => (
            <i className={kind} style={{ flexGrow: share }} key={kind} />
          ))}
        {/* What nobody drove by the panel: up to what was driven off the road, which stays to be seen. */}
        {panel === null ? null : <u style={{ left: percent(panel.at), right: percent(Math.min(offOf(way), (100 - panel.at) / 2)) }} />}
      </div>
      <p className="trmark">{panel === null ? null : <span style={{ right: percent(100 - panel.at) }}>{panel.words}</span>}</p>
    </div>
  );
}

/** The last of the bar falls apart into the grounds it was driven on, each as high as its part. */
function OffTheRoad({ way }: { way: Way }) {
  const light = useId();
  const { grounds, isOff } = way;
  return (
    <div className="trground" style={{ "--col": grounds.length } as React.CSSProperties}>
      <div className="trcols" aria-hidden="true">
        {isOff ? (
          <svg className="trbeam" viewBox="0 0 100 100" preserveAspectRatio="none">
            <defs>
              <linearGradient id={light} x1="0" y1="0" x2="0" y2="1">
                <stop offset="0" />
                <stop offset=".55" />
                <stop offset="1" />
              </linearGradient>
            </defs>
            <path fill={`url(#${light})`} d={`M${(100 - offOf(way)).toFixed(2)} 0H100V100H0Z`} />
          </svg>
        ) : (
          <p className="trnone">{T("Жодного з цих режимів не вмикали")}</p>
        )}
        {grounds.map((one) => (
          <Column one={one} isOff={isOff} key={one.mode} />
        ))}
      </div>
      <div className="trsoils">
        {grounds.map(({ mode }) => (
          <Soil mode={mode} key={mode} />
        ))}
      </div>
      <ul className="trlabels">
        {grounds.map(({ mode, name, km, note }) => (
          <li key={mode}>
            <b>{name}</b>
            <span className="sr">{` ${km ?? T("не вмикали")}, `}</span>
            <small>{note}</small>
          </li>
        ))}
      </ul>
    </div>
  );
}

function Column({ one: { km, height }, isOff }: { one: Ground; isOff: boolean }) {
  if (km === null) {
    return (
      <div className="trcol none">
        <b>{isOff ? T("не вмикали") : null}</b>
        <span className="trlift" />
      </div>
    );
  }
  const tall = { height: percent(height) };
  return (
    <div className="trcol">
      <b>{km}</b>
      <span className="trlift" style={tall} />
      <i style={tall} />
    </div>
  );
}
