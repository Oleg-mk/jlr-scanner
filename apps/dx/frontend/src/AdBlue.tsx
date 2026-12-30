import { AMOUNTS, chartOf, codesOf, factsOf, orderOf, tankOf, tilesOf, WARMTHS, type Chart, type Tank } from "./adblueView";
import type { AdBlueSnapshot } from "./contracts.generated";
import { isGoing } from "./course";
import { Head, type Go } from "./parts";
import type { SessionState } from "./session";
import { Facts, Quarter, Tiles } from "./Trial";
import { T } from "./words";

export interface AdBlueProps {
  state: SessionState;
  go: Go;
  onBegin: () => void;
  /** The drive on which the engine tries the catalyst. */
  onDrive: () => void;
  onStop: () => void;
  onReport: (opener: HTMLElement) => void;
}

/**
 * «AdBlue» (ADR-0059, the owner's «Так, будуємо» of 2026-12-29): SDD's two checks of the exhaust fluid on one page. Standing,
 * how much is in the tank and how much more goes in; and where the car warns though there is enough of it, the drive on which
 * the engine tries its catalyst: a point on the map of how warm it is and how much ammonia it holds, and one word on the gas.
 */
export function AdBlue({ state, go, onBegin, onDrive, onStop, onReport }: AdBlueProps) {
  const { adblue, model, saveFailed } = state;
  const seen = adblue === "failed" ? null : adblue;
  const isOn = adblue === null || isGoing(adblue);
  const nothing = <div className="empty">{isOn ? T("Зчитую…") : T("Чисел не зчитано.")}</div>;
  return (
    <>
      <Head page="adblue" go={go} />
      <Tiles tiles={tilesOf(seen)} />
      <div className="split rtsplit spsplit adsplit">
        <div className="panel adpanel">
          <div className="panelhead">
            <h3>{T("Бак AdBlue")}</h3>
          </div>
          {seen === null || seen.level === null ? (
            nothing
          ) : (
            <>
              <TankOf tank={tankOf(seen.level)} />
              <Facts facts={[codesOf(seen)]} />
            </>
          )}
        </div>
        <div className="panel adpanel">
          <div className="panelhead">
            <h3>{T("Каталізатор")}</h3>
            {seen?.hasDrive === true ? (
              <p className="mfsay">
                <span className="gbkey adkey" aria-hidden="true" />
                {T("тут двигун його перевіряє")}
              </p>
            ) : null}
          </div>
          {seen === null || (seen.level === null && seen.road === null) ? (
            nothing
          ) : seen.hasDrive ? (
            <>
              <Map check={seen} />
              <Facts facts={factsOf(seen)} />
            </>
          ) : (
            <div className="empty">{T("Для цього авто є лише перевірка рівня.")}</div>
          )}
        </div>
        <Quarter
          order={orderOf(adblue, model === null && !saveFailed)}
          go={go}
          isGoing={isOn}
          isReady={state.connected && state.here}
          onBegin={onBegin}
          onStart={onDrive}
          onStop={onStop}
          onReport={onReport}
        />
      </div>
    </>
  );
}

const percent = (place: number): string => `${place}%`;

/** The tank by its litres: what is in it, what still goes in, and its brim. */
function TankOf({ tank: { marks, full, level, room, when, said } }: { tank: Tank }) {
  return (
    <div className="adtank" role="img" aria-label={said}>
      <div className="adscale">
        {marks.map(([at, words]) => (
          <i key={words} style={{ bottom: percent(at) }}>
            {words}
          </i>
        ))}
      </div>
      <div className="adbody">
        <i className="adneck" />
        <div className="adwell">
          {level === null ? (
            <>
              <i className="adnone" />
              <b className="adask">?</b>
            </>
          ) : (
            <>
              <i className="adfill" style={{ height: percent(level[0]) }} />
              {room === null ? null : <i className="adroom" style={{ bottom: percent(level[0]), height: percent(room.height) }} />}
            </>
          )}
          <i className="adfull" style={{ bottom: percent(full[0]) }} />
        </div>
      </div>
      <div className="adsay">
        <p className="adtop" style={{ bottom: percent(full[0]) }}>
          {full[1]}
        </p>
        {level === null || room === null || room.words === null ? null : (
          <p className="adadd" style={{ bottom: percent(level[0] + room.height / 2) }}>
            <b>{room.words}</b>
            <small>{T("можна долити")}</small>
          </p>
        )}
        {/* What stands low in the tank keeps its words over the bottom. */}
        <p className="adin" style={{ bottom: `max(26px, ${percent((level?.[0] ?? full[0]) / 2)})` }}>
          <strong>{level === null ? "—" : level[1]}</strong>
          <small>{when}</small>
        </p>
      </div>
    </div>
  );
}

/** How warm the catalyst is across, how much ammonia it holds upwards, and where both are as they should be. */
function Map({ check }: { check: AdBlueSnapshot }) {
  const { zone, trail, dot }: Chart = chartOf(check);
  return (
    <div className="admap" aria-hidden="true">
      <div className="adyname">{T("запас аміаку: він утворюється з AdBlue й очищає вихлоп")}</div>
      <div className="ady">
        {AMOUNTS.map(([at, words]) => (
          <i key={words} style={{ top: percent(at) }}>
            {words}
          </i>
        ))}
      </div>
      <div className="adarea">
        <svg viewBox="0 0 100 100" preserveAspectRatio="none">
          <g className="grid">
            {AMOUNTS.map(([at]) => (
              <path d={`M0 ${at}H100`} key={at} />
            ))}
            {WARMTHS.slice(1, -1).map(([at]) => (
              <path d={`M${at} 0V100`} key={at} />
            ))}
          </g>
          <polygon className="zone" points={zone} />
          {trail === null ? null : <polyline className="trail" points={trail} />}
        </svg>
        <p className="adhint cold">
          <b>{T("холодний")}</b>
          {T("більше газу")}
        </p>
        <p className="adhint hot">
          <b>{T("гарячий")}</b>
          {T("менше газу")}
        </p>
        {dot === null ? null : <i className={`addot ${dot.tone}`.trim()} style={{ left: percent(dot.left), top: percent(dot.top) }} />}
      </div>
      <div className="adx">
        {WARMTHS.map(([at, words]) => (
          <i className={at <= 0 ? "first" : at >= 100 ? "last" : undefined} key={words} style={{ left: percent(at) }}>
            {at >= 100 ? `${words} °C` : words}
          </i>
        ))}
      </div>
    </div>
  );
}
