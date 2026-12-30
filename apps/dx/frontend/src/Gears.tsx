import type { GearsSnapshot } from "./contracts.generated";
import { dialOf, factsOfGears, groupsOf, type Row } from "./gearsView";
import { Facts, Mark } from "./Trial";
import { listed } from "./sayings";
import { T } from "./words";

/**
 * «Передачі коробки» (ADR-0057, amended on 2026-12-30; the owner's «Так, будуємо» of that day): the gear that is in, in the
 * middle of a ring that fills by a mark a second, and beside it every place of the lever and every gear with the clutches that
 * engage it and how it has done. What stands here changes while the car is driven, and nothing of it moves.
 */
export function Gears({ seen }: { seen: GearsSnapshot }) {
  const groups = groupsOf(seen);
  return (
    <>
      <div className="gkview">
        <Ring seen={seen} />
        <div className="gklist">
          {groups.map((group, at) => (
            <section key={group.title}>
              <div className="gkrow gkhead">
                <p>
                  <b>{group.title}</b>
                  <small>{group.note}</small>
                </p>
                {at === 0 ? <small>{T("фрикціони")}</small> : null}
              </div>
              <ul className="gkrows">
                {group.rows.map((row) => (
                  <Gear row={row} key={row.name} />
                ))}
              </ul>
            </section>
          ))}
        </div>
      </div>
      <Facts facts={factsOfGears(seen)} />
    </>
  );
}

const CENTRE = 100;
const RADIUS = 88;
/** Between two marks of the ring, in degrees. */
const GAP = 5;
const pointAt = (degrees: number): string => {
  const angle = (degrees * Math.PI) / 180;
  return `${(CENTRE + RADIUS * Math.sin(angle)).toFixed(2)} ${(CENTRE - RADIUS * Math.cos(angle)).toFixed(2)}`;
};

/** The gear that is in, large: read at a glance by the one who holds the laptop. */
function Ring({ seen }: { seen: GearsSnapshot }) {
  const { engaged, asked, seconds, of, isOff } = dialOf(seen);
  const each = 360 / of;
  return (
    <div className="gkdial">
      <div className={isOff ? "gkface off" : "gkface"}>
        <svg viewBox="0 0 200 200" aria-hidden="true">
          <circle cx={CENTRE} cy={CENTRE} r="76" />
          {Array.from({ length: of }, (_, at) => (
            <path className={at < seconds ? "on" : undefined} d={`M${pointAt(at * each + GAP / 2)}A${RADIUS} ${RADIUS} 0 0 1 ${pointAt((at + 1) * each - GAP / 2)}`} key={at} />
          ))}
          <text x={CENTRE} y="126" fontSize={78} textAnchor="middle">
            {engaged}
          </text>
        </svg>
        <p className="gkin">
          {T("увімкнено")}
          <span className="sr">{` ${engaged}`}</span>
        </p>
        <p className="gkask">{asked === null ? null : T("блок просить {x}", { x: asked })}</p>
      </div>
    </div>
  );
}

function Gear({ row }: { row: Row }) {
  const tone = `${row.tone}${row.isNow ? " now" : ""}`.trim();
  return (
    <li className={`gkrow ${tone}`.trim()} aria-current={row.isNow ? "step" : undefined}>
      <b>{row.name}</b>
      <span>{row.words}</span>
      <span className="gkdiscs">
        {row.clutches.length === 0 ? null : <span className="sr">{T("фрикціони {list}", { list: listed(row.clutches) })}</span>}
        {row.clutches.map((name) => (
          <Disc name={name} key={name} />
        ))}
      </span>
      <em>{row.state}</em>
      <Mark mark={row.mark} words={null} />
    </li>
  );
}

/** The plate of a clutch, small, with its letter: no picture, so that the letter is as large as any other word of its size. */
const Disc = ({ name }: { name: string }) => (
  <span className="gkdisc" aria-hidden="true">
    {name}
  </span>
);
