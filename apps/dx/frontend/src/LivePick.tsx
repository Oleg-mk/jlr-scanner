import { Fragment, memo, useMemo, type ReactNode } from "react";
import type { ModuleSurveyEntry, ReadableIdentifierSummary } from "./contracts.generated";
import {
  blockOffers,
  foundOf,
  MOST,
  offersOf,
  parameterName,
  partsOf,
  isSensor,
  roomFor,
  roomIn,
  sectionsOf,
  titlesOf,
  unitWord,
  valueText,
  type Beyond,
  type LiveState,
  type NameTables,
  type Offer,
} from "./liveView";
import { InProgram } from "./show/InProgram";
import { clock, counts, T, whole, type Language } from "./words";

interface SaidProps {
  /** So many numbers more the block may be asked for, and what it has said to them. */
  most: number;
  told: Beyond | undefined;
  /** The live reading goes on beside it. */
  isReading: boolean;
  isEngineOn: boolean;
}

interface PickProps extends SaidProps {
  readable: ModuleSurveyEntry[];
  /** The blocks' names, by block. */
  named: Record<string, string>;
  general: readonly ReadableIdentifierSummary[];
  set: string[];
  subject: LiveState["subject"];
  block: string;
  query: string;
  names: NameTables;
  lang: Language;
  /** What it has answered beyond its list is offered in place of the list. */
  isBeyond: boolean;
  canAsk: boolean;
  onBlock: (block: string) => void;
  onQuery: (query: string) => void;
  onBeyond: (block: string | null) => void;
  onAsk: (block: string) => void;
  onChoose: (key: string, on: boolean) => void;
  /** The way back to the code whose values are watched, or to the sensor; without one the list stands by itself. */
  onBack: (() => void) | null;
}

/** SDD's general list behind the search; the first sixty found are shown. */
const SHOWN = 60;
/** What a block has said stands at the name's right, and where it is long under it: words of a state sooner than a figure. */
const isLong = (said: string) => said.length > (/\d/.test(said) ? 16 : 12);

/** How the asking goes, or what came of it and when (ADR-0064): why there is nothing where there is nothing. */
function Said({ told, most, isReading, isEngineOn, count }: SaidProps & { count: number }) {
  if (most === 0) return <p className="lvsaid">{T("Більше питати нічого: у переліку є все, що дані мають для цього блока.")}</p>;
  if (told === undefined) return <p className="lvsaid">{T("Щоб запитати блок, потрібен зв’язок з авто.")}</p>;
  if (told === "failed") return <p className="lvsaid">{T("Блок не вдалося запитати.")}</p>;
  const { state, asked, planned, unanswered, notNow, ended, startedUnixMs } = told;
  const far = { i: asked, n: planned };
  if (state === "RUNNING") {
    const words = T("Питаю блок");
    return (
      <div className="progress byreads lvasking" role="progressbar" aria-label={words} aria-valuemin={0} aria-valuemax={planned} aria-valuenow={asked}>
        {`${words}: ${T("{i} з {n}", far)}`}
        {isReading ? <div className="asking">{T("Показники тим часом ідуть далі.")}</div> : null}
        <div className="bar">
          <i style={{ width: `${Math.round((100 * asked) / planned)}%` }} />
        </div>
      </div>
    );
  }
  const time = clock(new Date(startedUnixMs));
  const isSilent = ended === "SILENT" || unanswered === planned;
  const isWhole = ended === null && !isSilent;
  return (
    <p className="lvsaid">
      {isWhole ? null : isSilent ? T("Блок замовк: запитано {i} з {n}.", far) : T("Перервано: запитано {i} з {n}.", far)}
      {count > 0 || isWhole ? <span>{T("Блок відповів о {time}.", { time })}</span> : null}
      {count > 0 ? <span className="lvwhy">{T("У переліку для вашого авто цього немає.")}</span> : isWhole ? <span>{T("Додати до переліку нічого.")}</span> : null}
      {notNow > 0 && !isEngineOn ? (
        <span>
          {T("На {n} {w} зараз не відповів: запитайте ще раз, коли двигун працюватиме.", {
            n: notNow,
            w: counts(notNow, "запитання", "запитання", "запитань"),
          })}
        </span>
      ) : null}
    </p>
  );
}

/**
 * A block that answered, its parameters - the car's own first - and a search; or, in place of its
 * list, what it has answered beyond it. One thing is offered once: what the block has is not found
 * again in the general list under the same words and unit, nor told as more than the list, and one
 * the panel opened with from the general list stands ticked in the block's own.
 */
export const Pick = memo(function Pick({
  readable,
  named,
  general,
  set,
  subject,
  block,
  query,
  names,
  lang,
  most,
  told,
  isBeyond,
  canAsk,
  isReading,
  isEngineOn,
  onBlock,
  onQuery,
  onBeyond,
  onAsk,
  onChoose,
  onBack,
}: PickProps) {
  const entry = readable.find((one) => one.ecuFamily === block) ?? readable[0];
  const fam = entry.ecuFamily;
  const all = useMemo(() => offersOf(fam, general), [fam, general]);
  const view = useMemo(() => {
    void lang;
    const nameOf = (offer: Offer) => parameterName(offer.name, offer.texts, names);
    const wordsOf = (offer: Offer) => `${nameOf(offer)}|${offer.unit ?? ""}`;
    const held = blockOffers(entry);
    const inBlock = new Set([...held.own, ...held.type].map((offer) => offer.key));
    const byKey = new Map(all.map((offer) => [offer.key, offer]));
    const read = new Map<string, Offer>();
    for (const key of set) {
      const offer = byKey.get(key);
      if (offer !== undefined && !inBlock.has(key)) read.set(wordsOf(offer), offer);
    }
    const once = new Set<string>();
    const mapped = <O extends Offer>(list: O[]): O[] =>
      list
        .map((offer) => (set.includes(offer.key) ? offer : { ...offer, ...read.get(wordsOf(offer)) }))
        .filter((offer) => !once.has(offer.key) && Boolean(once.add(offer.key)));
    const own = mapped(held.own);
    const type = mapped(held.type);
    const mine = new Set([...own, ...type].map((offer) => offer.key));
    const same = new Set([...own, ...type].map(wordsOf));
    const rest = all.filter((offer) => !mine.has(offer.key) && !same.has(wordsOf(offer)));
    const beyond = mapped(foundOf(fam, told).filter((offer) => !same.has(wordsOf(offer))));
    return { own, type, rest, beyond, nameOf };
  }, [entry, fam, all, set, told, names, lang]);
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  const hit = (offer: Offer) => {
    const hay = `${view.nameOf(offer)} ${unitWord(offer.unit)}`.toLowerCase();
    return words.every((word) => hay.includes(word));
  };
  const titled = (list: Offer[]) => {
    const listed = new Map(list.map((offer) => [offer.key, offer]));
    return titlesOf([...listed.keys()], false, (key) => {
      const offer = listed.get(key);
      return offer === undefined ? partsOf(key).name : view.nameOf(offer);
    });
  };
  const a = view.own.filter(hit);
  const b = view.type.filter(hit);
  const g = words.length > 0 ? view.rest.filter(hit) : [];
  const shown = g.slice(0, SHOWN);
  const titles = titled([...view.own, ...view.type, ...shown]);
  const fits = roomFor({ set, subject });
  const option = (key: string, name: string, small: ReactNode, told = "") => {
    const on = set.includes(key);
    const off = !on && !fits(key);
    return (
      <label className={`lvopt${told}${off ? " off" : ""}`} key={key}>
        <input type="checkbox" className="lvbox" checked={on} disabled={off} onChange={(event) => onChoose(key, event.target.checked)} />
        <span>{name}</span>
        {small}
      </label>
    );
  };
  const group = (title: string, list: Offer[]) =>
    list.length === 0 ? null : (
      <>
        <div className="eyebrow lvgroup">{title}</div>
        {list.map((offer) => {
          const unit = unitWord(offer.unit);
          return option(offer.key, titles[offer.key], unit === "" ? null : <small>{unit}</small>);
        })}
      </>
    );
  const total = view.rest.length;
  const generalLine =
    words.length > 0 ? (
      g.length === 0 ? null : (
        <>
          {group(T("Загальний список"), shown)}
          {g.length > SHOWN ? <div className="lvmore">{T("Ще {n} — уточніть пошук.", { n: whole(g.length - SHOWN) })}</div> : null}
        </>
      )
    ) : (
      <div className="lvmore">
        {T("Загальний список — ще {n} {w}, знайдіть пошуком.", {
          n: whole(total),
          w: counts(total, "параметр", "параметри", "параметрів"),
        })}
      </div>
    );
  const nothing = <div className="picknone">{T("Нічого не знайдено.")}</div>;
  const count = view.beyond.length;
  const isAsking = told !== undefined && told !== "failed" && told.state === "RUNNING";
  const hits = view.beyond.filter(hit);
  const keys = hits.map((offer) => offer.key);
  const byKey = new Map(hits.map((offer) => [offer.key, offer]));
  const ask = () => {
    if (canAsk && most > 0) onAsk(fam);
  };
  const open = () => {
    onBeyond(fam);
    if (told === undefined || told === "failed") ask();
  };
  return (
    <div className="panel lvpick" id="lvpick">
      <div className="panelhead">
        <h3>{T("Додати параметри")}</h3>
      </div>
      <label className="eyebrow lvlabel" htmlFor="lvblock">
        {T("Блок")}
      </label>
      <select id="lvblock" className="lvsel" value={fam} onChange={(event) => onBlock(event.target.value)}>
        {readable.map((one) => {
          const held = blockOffers(one);
          return (
            <option key={one.ecuFamily} value={one.ecuFamily}>
              {`${one.ecuFamily} — ${named[one.ecuFamily] ?? one.ecuFamily} · ${held.own.length + held.type.length}`}
            </option>
          );
        })}
      </select>
      <input
        id="lvq"
        className="pickq lvq"
        type="search"
        placeholder={T("Пошук параметра")}
        aria-label={T("Пошук параметра")}
        autoComplete="off"
        value={query}
        onChange={(event) => onQuery(event.target.value)}
      />
      <InProgram of="parameters" />
      <div className="lvseg" role="group" aria-label={T("Що показати")}>
        <button type="button" aria-pressed={!isBeyond} onClick={() => onBeyond(null)}>
          {T("Перелік")}
        </button>
        <button type="button" aria-pressed={isBeyond} onClick={open}>
          {count > 0 && !isAsking ? T("Блок знає ще {n}", { n: whole(count) }) : T("Що ще знає блок?")}
        </button>
      </div>
      <div className="lvlistwrap">
        <div className="lvlist" role="group" aria-label={T("Параметри блоку {id}", { id: fam })} key={isBeyond ? "beyond" : "list"}>
          {isBeyond ? (
            <>
              <Said told={told} most={most} isReading={isReading} isEngineOn={isEngineOn} count={count} />
              {isAsking
                ? null
                : sectionsOf(keys, new Set(keys), titled(hits)).map(({ title, rows }) => (
                    <Fragment key={title ?? ""}>
                      {title === null ? null : <div className="eyebrow lvgroup">{title}</div>}
                      {rows.map(({ key, name }) => {
                        const value = valueText(byKey.get(key)?.value);
                        return option(key, name, <small>{value}</small>, isLong(value) ? " told long" : " told");
                      })}
                    </Fragment>
                  ))}
              {count > 0 && hits.length === 0 && !isAsking ? nothing : null}
            </>
          ) : a.length > 0 || b.length > 0 || g.length > 0 ? (
            <>
              {group(T("Для цього авто"), a)}
              {group(T("Для цього блоку"), b)}
              {generalLine}
            </>
          ) : words.length > 0 ? (
            nothing
          ) : (
            generalLine
          )}
        </div>
      </div>
      <div className="lvfoot">
        {subject === null ? (
          <div className="lvcount">
            <span className="lvword">{T("Вибрано")} </span>
            {T("{i} з {n}", { i: set.length, n: MOST })}
          </div>
        ) : (
          <div className="lvcount">{T("Можна додати ще {n}", { n: roomIn(set) })}</div>
        )}
        {isBeyond && canAsk && most > 0 && told !== undefined && !isAsking ? (
          <button className="secondary" type="button" onClick={ask}>
            {T("Запитати ще раз")}
          </button>
        ) : null}
      </div>
      {onBack === null ? null : (
        <button className="secondary lvturn" type="button" onClick={onBack}>
          ← {subject !== null && isSensor(subject.of) ? T("Повернутися до датчика") : T("Повернутися до коду")}
        </button>
      )}
    </div>
  );
});
