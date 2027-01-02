import type { ReactNode } from "react";
import logo from "../../../look/brand/prowlone-dx-corner-2x.webp";
import { buyingOf, type Buying, type Happening, type Says, type Topic } from "./buyingView";
import { carName, pictureOf } from "./cars";
import { isGoing } from "./course";
import { engineBrief } from "./engines";
import { Stat } from "./parts";
import { faultWord } from "./sayings";
import type { SessionState } from "./session";
import { Mark } from "./Trial";
import { wholeUnits, type MarkId } from "./trialView";
import type { View } from "./view";
import { clock, codes, dayShort, small, T, W } from "./words";

/**
 * «Перед купівлею»: the paper a person takes along to the one who sells the car (the owner, 2026-12-31; ADR-0062). One markup
 * is read in the window and printed: two sheets, the first of them for the talk and the second with what it rests on. What only
 * paper needs - whose it is, the place for a name, the foot - is not drawn on the screen (`onpaper`).
 */

export interface PaperOf {
  state: SessionState;
  view: View;
}

const GROUPS: ReadonlyArray<{ says: Says; name: string; mark: MarkId }> = [
  { says: "ASK", name: W("Про що спитати"), mark: "WARN" },
  { says: "FINE", name: W("Без зауважень"), mark: "GOOD" },
  { says: "BLIND", name: W("Авто цього не каже"), mark: "WAITING" },
];

const Brand = ({ children }: { children: ReactNode }) => (
  <div className="bybrand onpaper">
    <img src={logo} width={48} height={36} alt="" />
    <b>
      ProwlOne <i>DX</i>
    </b>
    <span>{children}</span>
  </div>
);

/** What the paper is, and of which car. */
export function Head({ state, view, its }: PaperOf & { its: Buying }) {
  const { car, year, vin, engine } = view.named;
  const picture = pictureOf(car, year);
  const at = state.readAt ?? new Date();
  return (
    <div className="bycar">
      <div>
        <div className="eyebrow">
          {`${dayShort(at)}, ${clock(at)} · ${T("відповіли блоки: {a} з {n}", { a: its.answered, n: its.known })}`}
        </div>
        <h3>{T("Перевірка перед купівлею")}</h3>
        <p className="byname" id="dlgdesc">
          {[carName(car), engine === null ? null : engineBrief(engine), year].filter((one) => one !== null).join(" · ")}
        </p>
        <dl>
          <dt>VIN</dt>
          <dd className="num">{vin ?? "—"}</dd>
          <dt>{T("На панелі приладів")}</dt>
          <dd>{its.dash ?? "—"}</dd>
        </dl>
      </div>
      {picture === null ? null : <img src={picture} width={960} height={469} alt="" />}
    </div>
  );
}

const Arrow = () => (
  <svg className="bya" viewBox="0 0 24 24" aria-hidden="true">
    <path d="M6 12h11M12.5 7.5 17 12l-4.5 4.5" />
  </svg>
);

const Row = ({ topic, mark }: { topic: Topic; mark: MarkId }) => (
  <div className="byrow">
    <Mark mark={mark} words={null} />
    <b>{topic.name}</b>
    <div>
      <p>{wholeUnits(topic.words)}</p>
      {topic.todo === null ? null : (
        <p className="todo">
          <Arrow />
          <span>{topic.todo}</span>
        </p>
      )}
    </div>
  </div>
);

const Part = ({ name, children }: { name: string; children: ReactNode }) => (
  <section className="bygroup">
    <h4>{name}</h4>
    {children}
  </section>
);

/** The first sheet: what a buyer goes to the talk with. */
function First({ its }: { its: Buying }) {
  const of = (says: Says) => its.topics.filter((topic) => topic.says === says);
  const [asks, fine, blind] = [of("ASK").length, of("FINE").length, of("BLIND").length];
  return (
    <>
      <div className="stats bysums">
        <Stat label="Про що спитати" value={asks} words={[asks > 0 ? T("з цього почніть розмову") : T("нічого особливого")]} />
        <Stat label="Без зауважень" value={fine} words={[T("за пам’яттю блоків")]} />
        <Stat label="Авто не каже" value={blind} words={[blind > 0 ? T("спитайте продавця") : T("усе потрібне прочитано")]} />
      </div>
      {GROUPS.map(({ says, name, mark }) => {
        const topics = of(says);
        return topics.length === 0 ? null : (
          <Part name={T(name)} key={says}>
            {topics.map((topic) => (
              <Row topic={topic} mark={mark} key={topic.name} />
            ))}
          </Part>
        );
      })}
      <p className="bybeyond">
        <b>{T("Чого блоки не знають.")}</b> {T("Кузов, фарбу, іржу, ходову, шини й течі огляньте, а їзду перевірте.")}
      </p>
    </>
  );
}

const PLACE: Record<Happening["place"], string | undefined> = { AHEAD: "ahead", NOW: "now", BEFORE: undefined };

/** The second one: what that rests on. */
function Details({ its }: { its: Buying }) {
  const { happenings, mileages, hits, others, same, untold, counted, unread } = its;
  const crashes = hits.map((facts, at) => (
    <Part name={hits.length > 1 ? T("Аварія {n}", { n: hits.length - at }) : T("Аварія")} key={at}>
      <dl className="byfacts">
        {facts.map(([name, value]) => (
          <div key={name}>
            <dt>{name}</dt>
            <dd>{wholeUnits(value)}</dd>
          </div>
        ))}
      </dl>
    </Part>
  ));
  const table = mileages.length === 0 ? null : (
    <Part name={T("Пробіг у пам’яті блоків")}>
      <table className="data">
        <thead>
          <tr>
            <th>{T("Блок")}</th>
            <th>{T("Пробіг")}</th>
            <th>{T("Різниця")}</th>
          </tr>
        </thead>
        <tbody>
          {mileages.map(([block, value, apart]) => (
            <tr key={block}>
              <td>{block}</td>
              <td className="num">{value}</td>
              <td className="num">{apart}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </Part>
  );
  return (
    <>
      {happenings.length === 0 ? null : (
        <Part name={T("Події за пробігом")}>
          <ol className="byline">
            {happenings.map(({ when, words, place }) => (
              <li className={PLACE[place]} key={`${when} ${words}`}>
                <b>{when}</b>
                <i />
                <span>{words}</span>
              </li>
            ))}
          </ol>
          {its.isAhead ? <p className="muted">{T("Вище за лінію стоїть те, що сталося на пробігу, якого панель ще не показує.")}</p> : null}
          {its.moreCodes > 0 ? <p className="muted">{T("Ще {codes} — у таблиці несправностей.", { codes: codes(its.moreCodes) })}</p> : null}
        </Part>
      )}
      {/* one hit stands beside the kilometres, two of them beside each other */}
      {crashes.length === 1 ? (
        <div className="bytwo">
          {table}
          {crashes}
        </div>
      ) : (
        <>
          {table}
          {crashes.length === 0 ? null : <div className="bytwo even">{crashes}</div>}
        </>
      )}
      {its.codes.length === 0 ? null : (
        <Part name={T("Несправності")}>
          <table className="data bycodes">
            <thead>
              <tr>
                <th>{T("Блок")}</th>
                <th>{T("Код")}</th>
                <th>{T("Опис")}</th>
                <th>{T("Вперше")}</th>
                <th>{T("Востаннє")}</th>
                <th>{T("Стан")}</th>
              </tr>
            </thead>
            <tbody>
              {its.codes.map((row, at) => (
                <tr key={`${row.block} ${row.code} ${at}`}>
                  <td>{row.block}</td>
                  <td className="num">{row.code}</td>
                  <td>{row.text}</td>
                  <td>{row.first}</td>
                  <td>{row.last}</td>
                  <td>{small(faultWord(row.state))}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </Part>
      )}
      {same.length + others.length + untold.length === 0 ? null : (
        <Part name={T("Номер авто в блоках")}>
          {others.length === 0 ? null : <p className="bysame">{T("Інший VIN назвали: {list}.", { list: others.map(([block, vin]) => `${small(block)} (${vin})`).join(", ") })}</p>}
          {same.length === 0 ? null : (
            <p className="bysame">
              {others.length + untold.length === 0
                ? T("Той самий VIN у всіх блоках, що відповіли ({n}).", { n: same.length })
                : T("Той самий VIN назвали: {list}.", { list: same.map(small).join(", ") })}
            </p>
          )}
          {untold.length === 0 ? null : <p className="muted">{T("VIN не назвали: {list}.", { list: untold.map(small).join(", ") })}</p>}
        </Part>
      )}
      {counted.length === 0 ? null : (
        <Part name={T("Двигун, коробка, акумулятор")}>
          <dl className="bymore">
            {counted.map(([name, value]) => (
              <div key={name}>
                <dt>{name}</dt>
                <dd>{value}</dd>
              </div>
            ))}
          </dl>
        </Part>
      )}
      {unread.length === 0 ? null : <p className="muted">{T("Не прочитано блоки: {list}.", { list: unread.join(", ") })}</p>}
    </>
  );
}

/** The report itself, once all that it needs has been read. */
export function Paper({ state, view, above }: PaperOf & { above: ReactNode }) {
  const its = buyingOf(state, view);
  const { car, year, vin } = view.named;
  const trust = T("Звіт каже, що пам’ятають блоки авто на час перевірки. Порожня пам’ять ще не означає, що нічого не було: після заміни блока запис зникає.");
  return (
    <>
      <section className="sheet buy first">
        {above}
        <Brand>prowlone.com</Brand>
        <Head state={state} view={view} its={its} />
        <First its={its} />
        <div className="bysign onpaper">
          <span>{T("Хто перевіряв")}</span>
          <i />
          <span>{T("Підпис")}</span>
          <i />
        </div>
        <div className="byfoot onpaper">
          <span>{trust}</span>
          <span>{T("Подробиці на наступному аркуші")}</span>
        </div>
      </section>
      <section className="sheet buy">
        <Brand>{`${carName(car)}, ${year} · VIN ${vin ?? "—"}`}</Brand>
        <Details its={its} />
        <div className="byfoot">
          <span>{trust}</span>
        </div>
      </section>
    </>
  );
}

/** How far the reading for the report has come. */
export function Reading({ state: { past, crashes, terrain } }: { state: SessionState }) {
  const [asked, planned] = past === null || past === "failed" ? [0, 0] : [past.asked, past.planned];
  const words = isGoing(crashes) ? T("Читаю пам’ять блока подушок") : isGoing(terrain) ? T("Читаю лічильники режимів") : T("Читаю пам’ять блоків");
  return (
    <div className="progress byreads" role="progressbar" aria-label={words} aria-valuemin={0} aria-valuemax={planned || undefined} aria-valuenow={asked}>
      {planned > 0 ? `${words}: ${T("{i} з {n}", { i: asked, n: planned })}` : words}
      <div className="asking">{T("Запалювання не вимикайте.")}</div>
      <div className="bar">
        <i style={{ width: `${planned > 0 ? Math.round((100 * asked) / planned) : 0}%` }} />
      </div>
    </div>
  );
}
