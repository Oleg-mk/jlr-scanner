import { AlarmCar } from "./AlarmCar";
import { factsOfAlarm, hasNone, listOfAlarm, oftenOf, orderOfAlarm, sensorOf, tilesOfAlarm, type AlarmList } from "./alarmView";
import { isPlaced, isSideAwaited } from "./carPlaces";
import { isTwoSeater } from "./cars";
import type { AlarmSwitch } from "./contracts.generated";
import { isGoing } from "./course";
import { Head, Stat, type Go } from "./parts";
import type { SessionState } from "./session";
import { Facts, Quarter, WouldBe } from "./Trial";
import { T } from "./words";

export interface AlarmProps {
  state: SessionState;
  go: Go;
  /** The page's views to choose between: they stand in the head of this one as in the others'. */
  views: React.ReactNode;
  onBegin: () => void;
  onReport: (opener: HTMLElement) => void;
  /** To the live values, and there the sensor that set it off. */
  onLive: (sensor: AlarmSwitch) => void;
}

/**
 * «Сигналізація», the third view of what the car remembers (ADR-0065, the owner's «Так, будуємо» of 2027-01-01): what set the
 * alarm off, when, and where on the car that is. SDD shows the same memory as a row of numbers and sends nobody to it. Everything
 * has its place from the first moment of the reading.
 */
export function Alarm({ state, go, views, onBegin, onReport, onLive }: AlarmProps) {
  const seen = state.alarm;
  const list = listOfAlarm(seen);
  const things = oftenOf(seen);
  const driver = seen === null || seen === "failed" ? null : seen.told.driver;
  const sensor = sensorOf(seen);
  const isNoted = isSideAwaited(things, driver);
  return (
    <>
      <Head page="mileage" go={go} />
      <div className="stats paired">
        {tilesOfAlarm(seen).map(({ title, figure, words }) => (
          <Stat key={title} label={title} value={figure} words={[words]} />
        ))}
      </div>
      <div className="split rtsplit crsplit">
        <div className="panel gbpanel crpanel">
          <div className="panelhead">
            <h3>{T("Що вмикало сигналізацію")}</h3>
            {views}
          </div>
          <div className="crview alview">
            {list === null ? (
              <WouldBe
                title={T("Що пам’ятає блок кузова")}
                lines={[T("Що вмикало сигналізацію: двері, капот, рух у салоні"), T("Дату й годину кожного разу"), T("Лише останні рази: найстаріший він забуває")]}
              />
            ) : (
              <Times list={list} />
            )}
            <section className={isNoted ? "crafter noted" : "crafter"}>
              <h4>
                {hasNone(seen) ? T("Жодне місце не спрацювало") : T("Де спрацювало")}
                {isPlaced(things) ? <small>{T("число — скільки разів")}</small> : null}
              </h4>
              <div className="crfig">
                <AlarmCar things={things} driver={driver} isTwoSeater={state.named !== null && isTwoSeater(state.named.car)} />
              </div>
              {isNoted ? <p className="crside">{T("Бік водія невідомий, тому намальовано не все.")}</p> : null}
            </section>
          </div>
          <Facts facts={factsOfAlarm(seen)} />
        </div>
        <Quarter
          order={orderOfAlarm(seen)}
          go={go}
          isGoing={seen === null || isGoing(seen)}
          isReady={state.connected && state.here}
          onBegin={onBegin}
          onStart={sensor === null ? undefined : () => onLive(sensor)}
          onReport={onReport}
        />
      </div>
    </>
  );
}

const Times = ({ list: { title, note, hasDays, rows } }: { list: AlarmList }) => (
  <section className={hasDays ? "allist" : "allist noday"}>
    <h4>
      {title}
      <small>{note}</small>
    </h4>
    <ol>
      {rows.map(({ day, hour, words, isMost }, at) => (
        <li className={[day === "" ? "" : "day", isMost ? "most" : ""].filter(Boolean).join(" ") || undefined} key={at}>
          {hasDays ? <time>{day}</time> : null}
          <b>{hour}</b>
          <span>{words}</span>
        </li>
      ))}
    </ol>
  </section>
);
