import type { TerrainMode, TerrainModeDriven, TerrainModes, TerrainModesRead, TerrainModesSnapshot } from "./contracts.generated";
import { unitWord } from "./liveView";
import type { Gone } from "./mileageTable";
import { listed } from "./sayings";
import type { Figures } from "./sessionsView";
import { mileageTile, NONE, NOTHING, unbroken, type Fact, type Order, type Tile, type Todo } from "./trialView";
import { codes, fixed, T, unit, W, whole } from "./words";

/**
 * «Бездоріжжя» (ADR-0068), told as the drawing the owner approved tells it («Так, будуємо», 2027-01-02): how far and how long the
 * car was driven in each of its modes for rough ground, what part of its whole way that is, and how the sum of the counters stands
 * to the mileage. The numbers are the block's own; the share, the average speed and the comparison are made here.
 */

type Seen = TerrainModesSnapshot | "failed" | null;

/** What the reading has come to: the page is one of these. */
type Came = "reading" | "failed" | "silent" | "partly" | "notnow" | "refused" | "unclear" | "told";

const WITHOUT: Record<Exclude<TerrainModesRead, "READ">, Exclude<Came, "reading" | "failed" | "told">> = {
  WAITING: "silent",
  NO_ANSWER: "silent",
  NOT_NOW: "notnow",
  REFUSED: "refused",
  NOT_UNDERSTOOD: "unclear",
};
const isRoad = ({ mode }: TerrainModeDriven): boolean => mode === "STANDARD" || mode === "DYNAMIC";
const cameOf = ({ read, modes }: TerrainModes): Came => {
  // One that counts the road alone tells nothing of rough ground.
  if (read === "READ") return modes.every(isRoad) ? "refused" : "told";
  return read === "NO_ANSWER" && modes.length > 0 ? "partly" : WITHOUT[read];
};
/** Nothing is asked of a block without a cable: that snapshot has not even begun. */
const stateOf = (seen: Seen): Came =>
  seen === "failed" || seen?.state === "IDLE" ? "failed" : seen === null || seen.state === "RUNNING" ? "reading" : cameOf(seen.told);

/** The car left while its block was being asked: what it had not said by then it has not answered. */
export const terrainUnanswered = (seen: Seen): Seen =>
  seen === null || seen === "failed" || seen.state !== "RUNNING"
    ? seen
    : { ...seen, state: "FINISHED", told: { ...seen.told, read: seen.told.read === "WAITING" ? "NO_ANSWER" : seen.told.read } };

/** What the history keeps is the last reading in which the block has told all of it: one it was silent in takes nothing from it. */
export const keptTerrain = (seen: Seen, before: TerrainModes | null): TerrainModes | null =>
  seen === null || seen === "failed" || !["told", "refused", "unclear"].includes(stateOf(seen)) ? before : seen.told;

// ------------------------------------------------------------------ what the numbers come to

/**
 * How the sum of the counters stands to the car's mileage. A block that saves whole kilometres each time the engine is switched off
 * may lose a few in a hundred of them, and wheels that spin add some: that is no reason to ask anybody anything.
 */
type Stand = "SAME" | "FEWER" | "ANEW" | "MORE" | "UNKNOWN";
const APART = 0.05;
const APART_KM = 1_000;
/** So much of the way is missing only where the counters were begun anew. */
const ANEW = 0.2;
/** A mode somebody has only tried out is no life off the road. */
const TRIED_KM = 10;
/** From so many kilometres on an average speed is said. */
const PACE_KM = 5;

const isOn = ({ km, seconds }: TerrainModeDriven): boolean => km > 0 || (seconds ?? 0) > 0;
const sum = (modes: readonly TerrainModeDriven[]): number => modes.reduce((all, { km }) => all + km, 0);

export interface Terrain {
  roads: TerrainModeDriven[];
  /** The modes for rough ground this car has, in the order of its switch. */
  grounds: TerrainModeDriven[];
  /** In all of its modes, in those for rough ground, and in those of them that no winter road asks for. */
  counted: number;
  off: number;
  rough: number;
  stand: Stand;
  /** What the car has gone, in km; none where that is not known, or its panel counts in other units. */
  gone: number | null;
}

export function terrainOf({ modes }: TerrainModes, gone: Gone | null): Terrain {
  const [roads, grounds] = [modes.filter(isRoad), modes.filter((one) => !isRoad(one))];
  const counted = sum(modes);
  const way = gone !== null && gone.unit === "km" ? Math.round(gone.value) : null;
  const apart = (part: number) => Math.max(APART_KM, (way ?? 0) * part);
  const stand: Stand =
    way === null ? "UNKNOWN" : counted - way > apart(APART) ? "MORE" : way - counted > apart(ANEW) ? "ANEW" : way - counted > apart(APART) ? "FEWER" : "SAME";
  return { roads, grounds, counted, off: sum(grounds), rough: sum(grounds.filter(({ mode }) => mode !== "GRASS_GRAVEL_SNOW")), stand, gone: way };
}

// ------------------------------------------------------------------ figures and names

const kmText = (km: number): string => unbroken(`${whole(km)} ${unit("km")}`);
/** One that was on, if only for a few hundred metres, is not one that never was. */
const farText = (one: TerrainModeDriven): string => (one.km > 0 ? kmText(one.km) : isOn(one) ? unbroken(T("менше {n}", { n: kmText(1) })) : kmText(0));
/** 2 760 год, 5,4 год, 40 хв: closer where there is less of it. */
export function timeText(seconds: number): string {
  const [minutes, hours] = [Math.round(seconds / 60), seconds / 3600];
  if (seconds > 0 && seconds < 60) return unbroken(T("менше {n}", { n: T("{n} хв", { n: 1 }) }));
  if (seconds > 0 && minutes < 60) return unbroken(T("{n} хв", { n: minutes }));
  return unbroken(T("{n} год", { n: hours < 20 ? fixed(hours, 1).replace(/[.,]0$/, "") : whole(hours) }));
}
/** «76 год · 33 км/год». */
function timeAndPace({ km, seconds }: TerrainModeDriven): string {
  if (seconds === null) return T("час невідомий");
  const pace = km >= PACE_KM && seconds > 0 ? unbroken(`${whole(km / (seconds / 3600))} ${unitWord("kph")}`) : null;
  return [timeText(seconds), pace].filter((one) => one !== null).join(" · ");
}
/** 2,8 %: closer where there is less of it, and nothing is made nought. */
function shareText(part: number, all: number): string {
  const share = all > 0 ? (part / all) * 100 : 0;
  const least = `${fixed(0.1, 1)} %`;
  if (share > 0 && share < 0.1) return unbroken(T("менше {n}", { n: least }));
  return unbroken(`${share < 10 ? fixed(share, 1).replace(/[.,]0$/, "") : whole(share)} %`);
}

interface Said {
  name: string;
  /** Inside a line: a road's mode is not spoken of there. */
  within?: string;
  /** What the car was driven through. */
  through?: string;
}
const MODES: Record<TerrainMode, Said> = {
  STANDARD: { name: W("Звичайний режим") },
  DYNAMIC: { name: W("Динамічний режим") },
  GRASS_GRAVEL_SNOW: { name: W("Трава, гравій, сніг"), within: W("трава, гравій і сніг") },
  MUD_RUTS: { name: W("Багнюка й колії"), within: W("багнюка"), through: W("багнюкою") },
  SAND: { name: W("Пісок"), within: W("пісок"), through: W("піском") },
  ROCK_CRAWL: { name: W("Каміння"), within: W("каміння"), through: W("камінням") },
};
const withinOf = ({ mode }: TerrainModeDriven): string => T(MODES[mode].within ?? MODES[mode].name);
/** Those driven in, the farthest first. */
const drivenOf = (modes: readonly TerrainModeDriven[]): TerrainModeDriven[] =>
  modes.filter(isOn).sort((a, b) => b.km - a.km || (b.seconds ?? 0) - (a.seconds ?? 0));
const throughOf = ({ grounds }: Terrain): string =>
  listed(grounds.flatMap((one) => (one.km > 0 && MODES[one.mode].through !== undefined ? [T(MODES[one.mode].through ?? "")] : [])));

// ------------------------------------------------------------------ the whole way, and the last of it enlarged

export interface Part {
  kind: "lost" | "road" | "fast" | "past" | "off";
  name: string;
  km: string;
  note: string;
  /** Of the bar, in hundredths; nothing of it where it is not drawn there. */
  share: number;
}
export interface Ground {
  mode: TerrainMode;
  name: string;
  /** None where the mode was never on. */
  km: string | null;
  note: string;
  /** Against the one driven in the most, in hundredths. */
  height: number;
}
export interface Way {
  parts: Part[];
  grounds: Ground[];
  /** Where the panel's own number stands on the bar, where the counters have gone past it. */
  panel: { at: number; words: string } | null;
  isOff: boolean;
}

/** None before all of it is here: without one of the distances the sum of the others says nothing. */
export function wayOf(seen: Seen, gone: Gone | null): Way | null {
  if (seen === null || seen === "failed" || stateOf(seen) !== "told") return null;
  const its = terrainOf(seen.told, gone);
  const { roads, grounds, counted, off, stand } = its;
  const way = its.gone ?? 0;
  const lost = stand === "ANEW" ? way - counted : 0;
  const all = Math.max(1, counted + lost);
  const of = (km: number) => (km / all) * 100;
  const isOff = grounds.some(isOn);
  const top = Math.max(1, ...grounds.map(({ km }) => km));
  return {
    parts: [
      ...(lost > 0 ? [{ kind: "lost" as const, name: T("Не нараховано"), km: kmText(lost), note: T("до того, як почали спочатку"), share: of(lost) }] : []),
      ...roads
        .filter((one) => one.mode === "STANDARD" || isOn(one))
        .map((one) => ({
          kind: one.mode === "STANDARD" ? ("road" as const) : ("fast" as const),
          name: T(MODES[one.mode].name),
          km: farText(one),
          note: timeAndPace(one),
          share: of(one.km),
        })),
      ...(stand === "MORE"
        ? [{ kind: "past" as const, name: gone?.isPanel ? T("Понад панель приладів") : T("Понад пробіг авто"), km: `+${kmText(counted - way)}`, note: T("звідки вони, невідомо"), share: 0 }]
        : []),
      {
        kind: "off",
        name: T("Бездоріжжя"),
        km: off > 0 || !isOff ? kmText(off) : unbroken(T("менше {n}", { n: kmText(1) })),
        note: stand === "SAME" ? T("{n} шляху", { n: shareText(off, counted) }) : T("{n} нарахованого", { n: shareText(off, counted) }),
        share: of(off),
      },
    ],
    grounds: grounds.map((one) => ({
      mode: one.mode,
      name: T(MODES[one.mode].name),
      km: isOn(one) ? farText(one) : null,
      note: timeAndPace(one),
      height: (one.km / top) * 100,
    })),
    panel: stand === "MORE" ? { at: of(way), words: gone?.isPanel ? T("{km} на панелі приладів", { km: kmText(way) }) : T("{km} за блоками авто", { km: kmText(way) }) } : null,
    isOff,
  };
}

// ------------------------------------------------------------------ the four numbers over the page

export function tilesOfTerrain(seen: Seen, gone: Gone | null): Tile[] {
  const came = stateOf(seen);
  const titles = [T("Бездоріжжям"), T("Час"), T("Найбільше")] as const;
  if (seen === null || seen === "failed" || came !== "told") {
    const words = came === "reading" ? T("зчитую") : came === "unclear" ? T("не зрозуміло") : T("не прочитано");
    return [...titles.map((title) => ({ title, figure: NONE, words })), mileageTile(gone)];
  }
  const { grounds, counted, off, stand } = terrainOf(seen.told, gone);
  const [most] = drivenOf(grounds);
  const isTold = grounds.every(({ seconds }) => seconds !== null);
  const seconds = grounds.reduce((all, one) => all + (one.seconds ?? 0), 0);
  const share = shareText(off, counted);
  return [
    {
      title: titles[0],
      figure: off > 0 || most === undefined ? kmText(off) : farText(most),
      words: stand === "SAME" ? T("{n} усього шляху", { n: share }) : T("{n} нарахованого", { n: share }),
    },
    { title: titles[1], figure: isTold ? timeText(seconds) : NONE, words: isTold ? T("у режимах бездоріжжя") : T("час невідомий") },
    { title: titles[2], figure: most === undefined ? NONE : farText(most), words: most === undefined ? T("жодного режиму") : withinOf(most) },
    mileageTile(gone),
  ];
}

// ------------------------------------------------------------------ what else its block says

/** Both stand there from the start: what is not known yet is being read. */
export function factsOfTerrain(seen: Seen, gone: Gone | null): readonly [sum: Fact, held: Fact] {
  const came = stateOf(seen);
  const faults = seen === null || seen === "failed" ? null : seen.told.faults;
  const counters = (): Fact => {
    if (seen === null || seen === "failed" || came !== "told") {
      return { mark: "WAITING", words: T("Лічильники режимів їзди"), note: came === "reading" ? T("зчитую…") : came === "unclear" ? T("не зрозуміло") : T("не прочитано") };
    }
    const { stand, counted, gone: way } = terrainOf(seen.told, gone);
    const all = { sum: kmText(counted), way: unbroken(whole(way ?? 0)) };
    if (stand === "SAME") return { mark: "GOOD", words: T("Лічильники сходяться з пробігом"), note: T("разом {sum} зі {way}", all) };
    if (stand === "FEWER") return { mark: "WARN", words: T("Нараховано менше за пробіг"), note: T("разом {sum} зі {way}", all) };
    if (stand === "ANEW") return { mark: "BAD", words: T("Лічильники знають не весь пробіг"), note: T("разом {sum} зі {way}", all) };
    if (stand === "MORE") return { mark: "BAD", words: T("Лічильники нарахували більше"), note: T("разом {sum}, а пробіг {way}", all) };
    return { mark: "WAITING", words: T("Порівняти з пробігом не вийде"), note: gone === null ? T("авто його не назвало") : T("його рахують не в кілометрах") };
  };
  const held = (): Fact => {
    const whose = T("він рахує режими Terrain Response");
    if (faults === null) return { mark: "WAITING", words: T("Коди в цьому блоці"), note: came === "reading" ? T("зчитую…") : T("блок не каже") };
    if (faults === 0) return { mark: "GOOD", words: T("Кодів у цьому блоці немає"), note: whose };
    return { mark: "BAD", words: T("У цьому блоці {codes}", { codes: codes(faults) }), note: T("вони серед несправностей") };
  };
  return [counters(), held()];
}

// ------------------------------------------------------------------ what it means, and what to look at

const result = (more: Partial<Order>): Order => ({ ...NOTHING, head: T("Підсумок"), ...more });
const steps = (title: string, list: string[], more: Partial<Todo> = {}): Todo => ({ title, text: null, steps: list, page: null, ...more });
/** What no counter tells. */
const UNSEEN = (): Todo => ({
  title: T("Чого тут не видно"),
  text: T("Режим вмикає водій. Якщо він їхав бездоріжжям і не вмикав його, лічильник цього не знає."),
  steps: [],
  page: null,
  hasReport: true,
});
const toTheHundred = (km: number): string => kmText(Math.round(km / 100) * 100);

export function orderOfTerrain(seen: Seen, gone: Gone | null, isKept: boolean): Order {
  const came = stateOf(seen);
  if (came === "reading") return result({ big: T("Читаю лічильники режимів"), text: T("Це кілька секунд. Запалювання не вимикайте.") });
  if (came === "failed" || seen === null || seen === "failed") {
    return result({ big: T("Прочитати не вдалося"), text: T("Перевірте кабель і запалювання та натисніть «Повторити».") });
  }
  if (came === "silent") {
    return result({
      big: T("Блок не відповів"),
      text: T("Якщо перемикача Terrain Response у цьому авто немає, то немає й блока. Якщо він є, увімкніть запалювання і натисніть «Повторити»."),
    });
  }
  if (came === "partly") return result({ big: T("Блок відповів не на все"), text: T("Без усіх чисел пробіг не порівняти. Натисніть «Повторити».") });
  if (came === "notnow") {
    return result({ big: T("Блок відповів: не зараз"), text: T("Лічильники в нього є, але зараз він їх не показує. Увімкніть запалювання і натисніть «Повторити».") });
  }
  if (came === "refused") return result({ big: T("Блок лічильників не дає"), text: T("На запит він відповів відмовою. Чи їздило авто бездоріжжям, звідси не видно.") });
  if (came === "unclear") {
    return result({
      big: T("Лічильники не зрозумілі"),
      text: T("Блок відповів, але не так, як мало бути в цього авто."),
      todo: [{ title: T("Допоможіть їх розібрати"), text: T("Відкрийте звіт, збережіть файл сесії й надішліть його нам."), steps: [], page: null, hasReport: true }],
    });
  }
  return result({ ...meaningOf(terrainOf(seen.told, gone), gone), foot: isKept ? T("Підсумок збережено в історії сесій.") : null });
}

function meaningOf(its: Terrain, gone: Gone | null): Partial<Order> {
  const { roads, grounds, counted, off, rough, stand } = its;
  const way = its.gone ?? 0;
  if (stand === "MORE") {
    const km = toTheHundred(counted - way);
    return {
      big: gone?.isPanel ? T("Більше, ніж на панелі") : T("Більше, ніж пробіг"),
      text: gone?.isPanel
        ? T("Лічильники нарахували на {km} більше, ніж показує панель приладів.", { km })
        : T("Лічильники нарахували на {km} більше, ніж пам’ятають інші блоки.", { km }),
      todo: [
        steps(T("Що перевірити"), [T("Пробіг в інших блоках авто."), T("Чи цей блок від цього авто, а не з іншого.")], {
          start: { words: T("Пробіг"), isMain: false, isHere: true },
        }),
      ],
    };
  }
  if (stand === "ANEW") {
    return {
      big: T("Лічильники почали спочатку"),
      text: T("Приблизно на {km}. Що було до того, невідомо.", { km: toTheHundred(way - counted) }),
      todo: [steps(T("Що з’ясувати"), [T("Чи стирали їх діагностичним приладом і навіщо."), T("Чи міняли блок, і чи не з іншого він авто.")], { hasReport: true })],
    };
  }
  if (counted === 0) return { big: T("Лічильники порожні"), text: T("Жодного кілометра ще не нараховано.") };
  if (rough >= TRIED_KM) {
    const light = off - rough;
    return {
      big: T("Їздило бездоріжжям"),
      text: [
        T("{km} — {through}.", { km: kmText(rough), through: throughOf(its) }),
        light > 0 ? T("Решта — трава, гравій і сніг: це могла бути й зимова дорога.") : null,
      ]
        .filter((one) => one !== null)
        .join(" "),
      todo: [steps(T("Що оглянути"), [T("Захист знизу, пороги й важелі."), T("Оливу в редукторах: чи не потрапила вода.")], { hasReport: true })],
    };
  }
  if (off >= TRIED_KM) {
    return {
      big: T("Лише трава, гравій, сніг"),
      text: [
        T("{km} у цьому режимі. Його вмикають і на звичайній зимовій дорозі.", { km: kmText(off - rough) }),
        rough > 0 ? T("Інші режими хіба що пробували: {km}.", { km: kmText(rough) }) : null,
      ]
        .filter((one) => one !== null)
        .join(" "),
      todo: [UNSEEN()],
    };
  }
  if (grounds.some(isOn)) {
    return {
      big: T("Режими лише пробували"),
      text: off > 0 ? T("Бездоріжжям тут усього {off} із {all}.", { off: kmText(off), all: kmText(counted) }) : T("Бездоріжжям тут менше кілометра."),
      todo: [UNSEEN()],
    };
  }
  return {
    big: T("Бездоріжжя не вмикали"),
    text:
      roads.filter(isOn).length > 1
        ? T("Усі {km} — у дорожніх режимах.", { km: kmText(counted) })
        : T("Усі {km} — у звичайному режимі.", { km: kmText(counted) }),
    todo: [UNSEEN()],
  };
}

// ------------------------------------------------------------------ what the history and the papers say of it

/** What the block has told, in a line. */
export function endOfTerrain(kept: TerrainModes | null): string | null {
  if (kept === null) return null;
  const came = cameOf(kept);
  if (came === "refused") return T("блок лічильників не дає");
  if (came === "unclear") return T("лічильники не зрозумілі");
  if (came !== "told") return null;
  const { grounds, off, counted } = terrainOf(kept, null);
  const all = kmText(counted);
  if (!grounds.some(isOn)) return T("не вмикали, нараховано {all}", { all });
  return T("{off} із {all} нарахованих", { off: off > 0 ? kmText(off) : T("менше {n}", { n: kmText(1) }), all });
}

/** Every mode in a line of its own, for the report. */
export const figuresOfTerrain = (kept: TerrainModes | null): Figures | undefined =>
  kept === null || cameOf(kept) !== "told"
    ? undefined
    : {
        head: [T("Режим їзди"), T("Пробіг"), T("Час")],
        lines: kept.modes.map((one) => [T(MODES[one.mode].name), farText(one), one.seconds === null ? NONE : timeText(one.seconds)]),
      };

/** What one who is about to buy the car is told of it (ADR-0062). */
export interface ForBuyer {
  /** It is a reason to look and to ask. */
  isToAsk: boolean;
  words: string;
  todo: string | null;
}
/** None where the block has not told it all. */
export function terrainForBuyer(kept: TerrainModes | null, gone: Gone | null): ForBuyer | null {
  if (kept === null || cameOf(kept) !== "told") return null;
  const its = terrainOf(kept, gone);
  const { grounds, counted, off, rough, stand } = its;
  const [part, all] = [kmText(off), kmText(counted)];
  const list = drivenOf(grounds)
    .filter(({ km }) => km > 0)
    .map((one) => unbrokenDash(T("{name} — {km}", { name: withinOf(one), km: kmText(one.km) })));
  if (stand === "ANEW" || counted === 0) {
    const anew = stand === "ANEW" ? T("Лічильники почали спочатку приблизно на {km}: що було до того, невідомо.", { km: toTheHundred((its.gone ?? 0) - counted) }) : T("Лічильники порожні.");
    return {
      isToAsk: true,
      words: [anew, off > 0 ? T("Відтоді: {list}.", { list: list.join("; ") }) : null].filter((one) => one !== null).join(" "),
      todo: T("Спитайте, чи їх стирали й навіщо, і чи міняли блок. Огляньте авто знизу."),
    };
  }
  if (rough >= TRIED_KM) {
    return {
      isToAsk: true,
      words: T("{off} із {all}: {list}.", { off: part, all, list: list.join("; ") }),
      todo: T("Огляньте захист знизу, пороги й важелі, перевірте оливу в редукторах."),
    };
  }
  if (off >= TRIED_KM) {
    return { isToAsk: false, words: T("У режимі «трава, гравій, сніг» {off} із {all}: це могла бути й зимова дорога.", { off: kmText(off - rough), all }), todo: null };
  }
  if (grounds.some(isOn)) return { isToAsk: false, words: T("Режими бездоріжжя лише пробували, а всього нараховано {all}.", { all }), todo: null };
  return { isToAsk: false, words: T("За {all} режимів бездоріжжя не вмикали. Чи їздило авто так без них, лічильник не знає.", { all }), todo: null };
}
/** A name and its figure go to the next line together. */
const unbrokenDash = (text: string): string => text.replace(/ (?=— )/, "\u00a0");
/** By how much the counters have gone past the mileage: a reason to doubt that one; none where they have not. */
export function countedPast(kept: TerrainModes | null, gone: Gone | null): number | null {
  if (kept === null || cameOf(kept) !== "told") return null;
  const { stand, counted } = terrainOf(kept, gone);
  return stand === "MORE" ? counted : null;
}
