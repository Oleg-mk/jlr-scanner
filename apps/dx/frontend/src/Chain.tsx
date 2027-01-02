import type { CSSProperties, ReactNode } from "react";
import { degrees, factsOf, kilometres, limitOf, orderOf, pointsOf, tilesOf, type Point } from "./chainView";
import type { CheckReading } from "./contracts.generated";
import { isGoing } from "./course";
import type { Go } from "./parts";
import { useRoom } from "./room";
import type { SessionState } from "./session";
import { sessionsOf } from "./sessionsView";
import { Facts, Mark, Quarter, Tiles } from "./Trial";
import { NONE } from "./trialView";
import type { View } from "./view";
import { T } from "./words";

export interface ChainProps {
  state: SessionState;
  view: View;
  go: Go;
  /** The keys of the engine's checks: this is one of them. */
  keys: ReactNode;
  onBegin: () => void;
  onStop: () => void;
  onReport: (opener: HTMLElement) => void;
}

/**
 * «Ланцюг ГРМ» (ADR-0067, the owner's «Так, будуємо» of 2027-01-02): the two shafts with the chain between them, how far it has
 * stretched on the upper one's dial, both angles against their limits, and the stretch from session to session.
 */
export function Chain({ state, view, go, keys, onBegin, onStop, onReport }: ChainProps) {
  const { chain, model, saveFailed } = state;
  const seen = chain === "failed" ? null : chain;
  const isOn = chain === null || isGoing(chain);
  const points = pointsOf(sessionsOf(state, view));
  return (
    <>
      <Tiles tiles={tilesOf(seen, state, view, points)} />
      <div className="split rtsplit spsplit">
        <div className="panel mfpanel gbpanel">
          <div className="panelhead">
            <h3>{T("Ланцюг ГРМ")}</h3>
            <p className="mfsay">
              <span className="gbkey" aria-hidden="true" />
              {T("норма")}
            </p>
            {keys}
          </div>
          {seen === null || seen.stretch.max === null ? (
            <div className="empty">{isOn ? T("Зчитую…") : T("Чисел не зчитано.")}</div>
          ) : (
            <>
              <div className="chview">
                <Wheels stretch={seen.stretch} />
                <div className="chlist">
                  <Measure name={T("Розтягнення ланцюга")} note={T("норма від {min} до {max}", limitsOf(seen.stretch))} reading={seen.stretch} scale={STRETCH} />
                  <Measure
                    name={T("Зсув розподільного вала")}
                    note={T("норма від {min} до {max}, далі поршень може дістати клапан", limitsOf(seen.shift))}
                    reading={seen.shift}
                    scale={SHIFT}
                  />
                  <Grown points={points} max={seen.stretch.max} isOn={isOn} />
                </div>
              </div>
              <Facts facts={factsOf(seen, state, view)} />
            </>
          )}
        </div>
        <Quarter
          order={orderOf(chain, points, model === null && !saveFailed)}
          go={go}
          isGoing={isOn}
          isReady={state.connected && state.here}
          onBegin={onBegin}
          onStop={onStop}
          onReport={onReport}
        />
      </div>
    </>
  );
}

const limitsOf = ({ min, max }: CheckReading) => ({ min: limitOf(min), max: limitOf(max) });
const isOut = ({ value, fits }: CheckReading): boolean => value !== null && fits === false;
const percent = (place: number): string => `${place.toFixed(1)}%`;

// ------------------------------------------------------------------ the two shafts and the chain

/** The shafts' centres and the chain's radius on each: the camshaft's wheel has twice the teeth of the crankshaft's. */
const X = 170;
const [CAM, CRANK] = [132, 337];
const [WIDE, NARROW] = [109, 54.5];
/** What the drawing is of, in its own units. */
const SEEN = { left: 44, top: 12, width: 306, height: 392 };
/** The dial on the camshaft's wheel: its degrees from and to, over so much of a turn. */
const DIAL = { from: -5, to: 15, turn: 260 };
const RADIUS = 84;
/** How far out the slack strand of a stretched chain hangs. */
const SLACK = 44;

const point = (y: number, distance: number, angle: number): string => {
  const at = (angle * Math.PI) / 180;
  return `${(X + distance * Math.sin(at)).toFixed(1)} ${(y - distance * Math.cos(at)).toFixed(1)}`;
};
const turnOf = (value: number): number => {
  const shown = Math.min(DIAL.to, Math.max(DIAL.from, value));
  return -DIAL.turn / 2 + ((shown - DIAL.from) / (DIAL.to - DIAL.from)) * DIAL.turn;
};
const arc = (from: number, to: number): string => `M${point(CAM, RADIUS, from)}A${RADIUS} ${RADIUS} 0 ${to - from > 180 ? 1 : 0} 1 ${point(CAM, RADIUS, to)}`;
const ray = (from: number, to: number, angle: number): string => `M${point(CAM, from, angle)}L${point(CAM, to, angle)}`;

/** Where the chain leaves the two wheels, on each side. */
const lean = (WIDE - NARROW) / (CRANK - CAM);
const aside = Math.sqrt(1 - lean * lean);
const touch = (y: number, radius: number, side: 1 | -1): [number, number] => [X + side * radius * aside, y + radius * lean];
const words = ([x, y]: readonly [number, number]): string => `${x.toFixed(1)} ${y.toFixed(1)}`;
const LEFT = [touch(CAM, WIDE, -1), touch(CRANK, NARROW, -1)] as const;
const RIGHT = [touch(CAM, WIDE, 1), touch(CRANK, NARROW, 1)] as const;
const HANGS: readonly [number, number] = [(RIGHT[0][0] + RIGHT[1][0]) / 2 + aside * SLACK, (RIGHT[0][1] + RIGHT[1][1]) / 2 + lean * SLACK];
const chainPath = (isSlack: boolean): string =>
  `M${words(LEFT[0])}L${words(LEFT[1])}A${NARROW} ${NARROW} 0 0 0 ${words(RIGHT[1])}${isSlack ? `Q${words(HANGS)} ` : "L"}${words(RIGHT[0])}A${WIDE} ${WIDE} 0 1 0 ${words(LEFT[0])}Z`;

function Wheel({ y, radius, teeth }: { y: number; radius: number; teeth: number }) {
  const step = ((Math.PI * (radius - 7)) / teeth).toFixed(3);
  return (
    <>
      <circle className="chdisc" cx={X} cy={y} r={radius - 9} />
      <circle className="chteeth" cx={X} cy={y} r={radius - 7} strokeDasharray={`${step} ${step}`} />
    </>
  );
}

/** A shaft's name, each of its words on a line of its own. */
const Named = ({ x, y, name }: { x: number; y: number; name: string }) => (
  <>
    {name.split(" ").map((word, line) => (
      <text x={x} y={y} dy={line === 0 ? undefined : "1.3em"} key={word}>
        {word}
      </text>
    ))}
  </>
);

/** What it shows is said again beside it in words and figures. */
function Wheels({ stretch }: { stretch: CheckReading }) {
  const [box, room] = useRoom();
  const { value, min, max } = stretch;
  const isBad = isOut(stretch);
  const scale = Math.min(room.width / SEEN.width, room.height / SEEN.height);
  // The words keep their size whatever the drawing has come to.
  const size = { "--k": scale > 0 ? 1 / scale : 1 } as CSSProperties;
  return (
    <div className="chfig" ref={box}>
      <svg className={isBad ? "chwheel bad" : "chwheel"} viewBox={`${SEEN.left} ${SEEN.top} ${SEEN.width} ${SEEN.height}`} style={size} aria-hidden="true">
        <Wheel y={CAM} radius={WIDE} teeth={42} />
        <Wheel y={CRANK} radius={NARROW} teeth={21} />
        <circle className="chhub" cx={X} cy={CRANK} r={15} />
        <path className="chhub" d={`M${X - 8} ${CRANK}h16M${X} ${CRANK - 8}v16`} />
        {isBad ? <path className="chwas" d={`M${words(RIGHT[1])}L${words(RIGHT[0])}`} /> : null}
        <path className="chlinks" d={chainPath(isBad)} />
        <path className="chpins" d={chainPath(isBad)} />
        <path className="chrange" d={arc(-DIAL.turn / 2, DIAL.turn / 2)} />
        {min === null || max === null ? null : (
          <>
            <path className="chzone" d={arc(turnOf(min), turnOf(max))} />
            {[min, max].map((edge) => {
              const [x, y] = point(CAM + 5, 62, turnOf(edge)).split(" ");
              return (
                <g key={edge}>
                  <path className="chedge" d={ray(76, 92, turnOf(edge))} />
                  <text className="chnum" x={x} y={y} textAnchor="middle">
                    {limitOf(edge)}
                  </text>
                </g>
              );
            })}
          </>
        )}
        {value === null ? null : <path className="chhand" d={ray(72, 97, turnOf(value))} />}
        <text className="chbig" x={X} y={CAM + 22} fontSize={40} textAnchor="middle">
          {value === null ? NONE : degrees(value)}
        </text>
        <text className="chword" x={X} y={CAM + 46} textAnchor="middle">
          {value === null ? T("ще не зчитано") : T("розтягнення")}
        </text>
        <Named x={X + 84} y={28} name={T("розподільний вал")} />
        <Named x={X + 76} y={372} name={T("колінчастий вал")} />
      </svg>
    </div>
  );
}

// ------------------------------------------------------------------ an angle against its limits

type Scale = readonly [from: number, to: number];
const STRETCH: Scale = [-5, 15];
const SHIFT: Scale = [-12, 16];

function Measure({ name, note, reading, scale: [from, to] }: { name: string; note: string; reading: CheckReading; scale: Scale }) {
  const { value, min, max } = reading;
  const placeOf = (at: number) => ((Math.min(to, Math.max(from, at)) - from) / (to - from)) * 100;
  const isBad = isOut(reading);
  return (
    <section className={isBad ? "chone bad" : "chone"}>
      <div className="chline">
        <p>
          <b>{name}</b>
          <small>{note}</small>
        </p>
        <strong>{value === null ? NONE : degrees(value)}</strong>
        <Mark mark={value === null ? "WAITING" : isBad ? "BAD" : "GOOD"} words={value === null ? null : isBad ? T("за межею") : T("у нормі")} />
      </div>
      <div className="gbbar" aria-hidden="true">
        {min === null || max === null ? null : <i className="zone" style={{ left: percent(placeOf(min)), right: percent(100 - placeOf(max)) }} />}
        {value === null ? null : <i className="fill" style={{ left: percent(placeOf(Math.min(0, value))), width: percent(Math.abs(placeOf(value) - placeOf(0))) }} />}
        <i className="zero" style={{ left: percent(placeOf(0)) }} />
        {value === null ? null : <i className="at" style={{ left: percent(placeOf(value)) }} />}
      </div>
      <div className="gbticks" aria-hidden="true">
        {[min, 0, max].map((at) =>
          at === null ? null : (
            <i style={{ left: percent(placeOf(at)) }} key={at}>
              {limitOf(at)}
            </i>
          ),
        )}
      </div>
    </section>
  );
}

// ------------------------------------------------------------------ from session to session

/** The chart's height in degrees: the limit stands well within it. */
const HEIGHT = 10;
/** A figure stands over its point, and under it where the limit's line is near. */
const NEAR = 3.1;

function Grown({ points, max, isOn }: { points: readonly Point[]; max: number; isOn: boolean }) {
  const isFirst = points.length === 0 || (points.length === 1 && points[0].isNow);
  const height = Math.max(HEIGHT, ...points.map(({ value }) => Math.ceil(value) + 1));
  const up = ({ value }: Point) => (Math.max(0, value) / height) * 100;
  const along = (at: number) => ((at + 0.5) / points.length) * 100;
  const toneOf = ({ value }: Point) => (value > max ? "bad" : value > max - NEAR ? "low" : "");
  return (
    <section className="chpast">
      <div className="chline">
        <p>
          <b>{T("Як змінювалося розтягнення")}</b>
          <small>{isFirst ? T("порівняти ще нема з чим") : T("від сесії до сесії")}</small>
        </p>
      </div>
      {isFirst ? (
        <div className="charea none">
          <p>
            {isOn || points.length === 0
              ? T("Це буде перше вимірювання. Після другого тут буде видно, чи ланцюг розтягується далі.")
              : T("Це перше вимірювання. Після другого тут буде видно, чи ланцюг розтягується далі.")}
          </p>
        </div>
      ) : (
        <>
          <div className="charea" aria-hidden="true">
            <i className="chlimit" style={{ bottom: percent((max / height) * 100) }} />
            <span className="chlimitsay" style={{ bottom: percent((max / height) * 100) }}>
              {T("межа {max}", { max: limitOf(max) })}
            </span>
            <svg viewBox="0 0 100 100" preserveAspectRatio="none">
              <polyline points={points.map((one, at) => `${along(at).toFixed(2)},${(100 - up(one)).toFixed(2)}`).join(" ")} />
            </svg>
            {points.map((one, at) => {
              const [place, tone] = [{ left: percent(along(at)), bottom: percent(up(one)) }, toneOf(one)];
              return (
                <span key={at}>
                  <i className={["chdot", tone === "bad" ? "bad" : "", one.isNow ? "now" : ""].filter(Boolean).join(" ")} style={place} />
                  <b className={tone || undefined} style={place}>
                    {degrees(one.value)}
                  </b>
                </span>
              );
            })}
          </div>
          <ul className="chdays">
            {points.map((one, at) => (
              <li key={at}>
                <b className={one.value > max ? "bad" : undefined} aria-hidden="true">
                  {degrees(one.value)}
                </b>
                <span className="sr">{`${degrees(one.value)}, `}</span>
                {one.day}
                <small>{kilometres(one) ?? NONE}</small>
              </li>
            ))}
          </ul>
        </>
      )}
    </section>
  );
}
