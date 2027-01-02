import { ageText, batteryOf, CHARGE, DRAIN_MA, FULL_COUNT } from "./batteryView";
import { degrees } from "./chainView";
import type { CarPastKind, CarPastReading, CarPastSnapshot, CrashRecords, CrashRecordSnapshot } from "./contracts.generated";
import { keptChain } from "./course";
import { cameOfCrashes, factsOfHit, hitInShort, hitSentence, keptCrashes, lookAfterHits } from "./crashView";
import { CLUSTER, goneOf, mileageOf, type MileageRow } from "./mileageTable";
import { listed, unitText, voltsText } from "./sayings";
import type { SessionState } from "./session";
import { currentSession } from "./sessionsView";
import { countedPast, keptTerrain, terrainForBuyer } from "./terrainView";
import { howOften, unbroken } from "./trialView";
import { ANSWERED, nameOfBlock, type Block, type Fault, type FaultState, type View } from "./view";
import { codes, counts, dayShort, inBlocks, raised, small, T, unit, W, whole } from "./words";

/**
 * «Перед купівлею» (the owner, 2026-12-31; ADR-0062): what the car's blocks remember of its past, put as one who is about to
 * buy it needs it - what to ask about, what is without remarks, and what this car does not tell. It is no verdict: a block that
 * was replaced has nothing to tell of what was before it, and what a number comes from the seller may explain.
 */

/** A number so much ahead of the panel's, or behind it, is not the same one read a little later. Ours: equal counts are equal to the kilometre. */
export const APART_KM = 100;
/** Codes erased no farther back than this may simply not have come back yet. */
export const LATELY_KM = 100;
/** The most the standard's own counters can tell: two bytes of kilometres, and one of warm-ups. */
const MOST_ERASED_KM = 65_535;
const MOST_WARM_UPS = 255;
/** So many of the codes' moments stand among the events; the rest are in their table. */
const EVENTS_OF_CODES = 6;

export type Says = "ASK" | "FINE" | "BLIND";
/** One thing a buyer wants to know, what the car says of it, and what to do because of that. */
export interface Topic {
  says: Says;
  name: string;
  words: string;
  todo: string | null;
}

/** Something that happened, by the car's distance: farther than the panel shows, now, or before. */
export interface Happening {
  when: string;
  words: string;
  place: "AHEAD" | "NOW" | "BEFORE";
}

export interface CodeRow {
  block: string;
  code: string;
  text: string;
  first: string;
  last: string;
  state: FaultState;
}

export interface Buying {
  topics: Topic[];
  /** The panel's number, in its own unit. */
  dash: string | null;
  /** The blocks that answered, of those that are on the car as far as is known. */
  answered: number;
  known: number;
  happenings: Happening[];
  /** How many of the codes' moments are not among them. */
  moreCodes: number;
  isAhead: boolean;
  mileages: Array<[block: string, value: string, apart: string]>;
  hits: Array<Array<[name: string, value: string]>>;
  codes: CodeRow[];
  /** The blocks that hold the car's own number, those that hold another with it, and those that hold none. */
  same: string[];
  others: Array<[block: string, vin: string]>;
  untold: string[];
  counted: Array<[name: string, value: string]>;
  unread: string[];
}

type Told = CarPastReading & { number: number };
const toldOf = (past: CarPastSnapshot | null, kind: CarPastKind): Told[] =>
  (past?.readings ?? []).filter((one): one is Told => one.kind === kind && one.read === "TOLD" && one.number !== null);

const kmText = (km: number): string => unbroken(`${whole(km)} ${unit("km")}`);
const topic = (says: Says) => (name: string, words: string, todo: string | null = null): Topic => ({ says, name, words, todo });
const [ask, fine, blind] = [topic("ASK"), topic("FINE"), topic("BLIND")];

/** All that is known of the car by the hour the report is made. */
interface Known {
  state: SessionState;
  view: View;
  past: CarPastSnapshot | null;
  crashes: CrashRecords | null;
  /** The panel's row, where its number may be compared. */
  dash: MileageRow | null;
  /** The other blocks' rows that may be. */
  rows: MileageRow[];
  /** Where the car is now, in km: by its panel, or by what most of its blocks hold. */
  now: number | null;
  faults: Fault[];
}

const knownOf = (state: SessionState, view: View): Known => {
  const { compared } = mileageOf(view.blocks, state.mileage);
  const dash = compared.find(({ block }) => block.id === CLUSTER) ?? null;
  const here = dash === null ? view.mileage : { value: dash.km ?? 0, unit: dash.unit };
  const seen: CrashRecordSnapshot | "failed" | null = state.crashes;
  return {
    state,
    view,
    past: state.past === "failed" ? null : state.past,
    crashes: keptCrashes(seen, state.crashesBefore),
    dash,
    rows: compared.filter((row) => row !== dash),
    now: here !== null && here.unit === "km" ? here.value : null,
    faults: currentSession(state, view).found ?? [],
  };
};

const mileText = (row: MileageRow): string => unbroken(`${whole(row.km ?? 0)} ${unitText(row.unit)}`);
/** By how much a block's number is ahead of the panel's, or of what most blocks hold. */
const aheadOf = (row: MileageRow, { dash, view }: Known): number => (row.km ?? 0) - (dash?.km ?? view.mileage?.value ?? 0);
const isAheadOfPanel = (km: number | null | undefined, { now }: Known): km is number => km != null && now !== null && km - now > APART_KM;
/** What the blocks count beyond the panel, the most first: those of one number together. */
function countsAhead(known: Known): Array<{ km: number; blocks: Block[] }> {
  const held = new Map<number, Block[]>();
  for (const row of known.rows) {
    if (aheadOf(row, known) <= APART_KM) continue;
    const km = Math.round(row.km ?? 0);
    held.set(km, [...(held.get(km) ?? []), row.block]);
  }
  return [...held].sort(([a], [b]) => b - a).map(([km, blocks]) => ({ km, blocks }));
}

const named = (blocks: readonly Block[]): string => listed(blocks.map(({ name }) => small(name)));

// ------------------------------------------------------------------ topic by topic

function mileageTopic(known: Known): Topic {
  const { dash, rows, view, crashes, faults } = known;
  const name = T("Пробіг");
  const papers = T("Спитайте, чи міняли панель приладів, і попросіть папери про пробіг.");
  if (dash === null) {
    if (view.mileage === null) return blind(name, T("Жоден блок не назвав пробігу."), T("Звірте панель приладів із сервісною книжкою."));
    const km = unbroken(`${whole(view.mileage.value)} ${unitText(view.mileage.unit)}`);
    return blind(name, T("Панель приладів свого числа не дала, а в інших блоках {km}.", { km }), T("Звірте його з тим, що на панелі."));
  }
  const shown = mileText(dash);
  const [most] = countsAhead(known);
  if (most !== undefined) {
    const km = unbroken(`${whole(most.km)} ${unitText(dash.unit)}`);
    const { blocks } = most;
    const words =
      blocks.length === 1
        ? T("На панелі приладів {shown}, а в блоці «{block}» {km}.", { shown, block: blocks[0].name, km })
        : blocks.length > 3
          ? T("На панелі приладів {shown}, а в {n} {where} {km}.", { shown, n: blocks.length, where: inBlocks(blocks.length), km })
          : T("На панелі приладів {shown}, а {blocks} пам’ятають {km}.", { shown, blocks: named(blocks), km });
    return ask(name, words, papers);
  }
  // A thing written down at a mileage the panel has not come to yet says the same.
  const hit = Math.max(0, ...(crashes?.carNumber === "ANOTHER" ? [] : (crashes?.crashes ?? [])).map(({ odometer }) => odometer ?? 0));
  if (isAheadOfPanel(hit, known)) return ask(name, T("На панелі приладів {shown}, а удар записано на {km}.", { shown, km: kmText(hit) }), papers);
  const moments = faults.flatMap((fault) => [fault.kept?.first, fault.kept?.last].map((moment) => ({ fault, km: moment?.kilometres ?? 0 })));
  const last = moments.sort((a, b) => b.km - a.km).at(0);
  if (last !== undefined && isAheadOfPanel(last.km, known)) {
    return ask(name, T("На панелі приладів {shown}, а код {code} записано на {km}.", { shown, code: last.fault.code, km: kmText(last.km) }), papers);
  }
  // What the modes for rough ground were driven comes out of the same kilometres.
  const counted = countedPast(groundOf(known), goneOf(view, known.state.mileage));
  if (counted !== null) return ask(name, T("На панелі приладів {shown}, а лічильники режимів їзди нарахували {km}.", { shown, km: kmText(counted) }), papers);
  const behind = rows.filter((row) => aheadOf(row, known) < -APART_KM);
  if (behind.length === 1) {
    const [{ block }] = behind;
    return ask(
      name,
      T("На панелі приладів {shown}, а в блоці «{block}» лише {km}: його могли поставити пізніше.", { shown, block: block.name, km: mileText(behind[0]) }),
      T("Спитайте, чи його міняли й чому."),
    );
  }
  if (behind.length > 1) {
    const { length } = behind;
    return ask(
      name,
      T("На панелі приладів {shown}, а в {n} {where} менше: їх могли поставити пізніше.", { shown, n: length, where: inBlocks(length) }),
      T("Спитайте, чи їх міняли й чому."),
    );
  }
  const same = rows.length;
  if (same === 0) return blind(name, T("На панелі приладів {shown}. Порівняти нема з чим: інші блоки пробігу не назвали.", { shown }), T("Попросіть папери про пробіг."));
  return fine(name, T("На панелі приладів {shown}. Пробіг ще в {n} {where} з цим сходиться, і жоден запис не випереджає панель.", { shown, n: same, where: inBlocks(same) }));
}

function crashTopic({ view, crashes, past, state }: Known): Topic {
  const name = T("Аварії");
  const look = T("Огляньте кузов і спитайте про ремонт.");
  const says = toldOf(past, "CRASH").filter(({ number }) => number > 0);
  const [counted] = toldOf(past, "CRASHES").sort((a, b) => b.number - a.number);
  const signs = [
    says.length === 1
      ? T("Про удар пам’ятає блок «{block}».", { block: nameOfBlock(view, says[0].ecuFamily) })
      : says.length > 1
        ? T("Про удар пам’ятають блоки: {list}.", { list: says.map((one) => small(nameOfBlock(view, one.ecuFamily))).join(", ") })
        : null,
    counted !== undefined && counted.number > 0
      ? T("Лічильник ударів у блоці «{block}»: {n}.", { block: nameOfBlock(view, counted.ecuFamily), n: counted.number })
      : null,
  ].filter((one) => one !== null);
  const came = cameOfCrashes(crashes);
  if (crashes?.carNumber === "ANOTHER" && came !== "silent") {
    const words = came === "crash" ? T("Блок подушок від іншого авто, і записане в ньому сталося з тією машиною.") : T("Блок подушок від іншого авто: про аварії цього він не знає.");
    return ask(name, [words, ...signs].join(" "), T("Спитайте, чому блок міняли: так роблять і після аварії."));
  }
  if (crashes !== null && came === "crash") {
    return ask(crashes.crashes.length > 1 ? name : T("Аварія"), crashes.crashes.map(hitSentence).join(" "), lookAfterHits(crashes.crashes));
  }
  if (signs.length > 0) {
    const not = came === "none" ? T("Блок подушок його не записав.") : T("Подробиць авто не дало.");
    return ask(name, [...signs, not].join(" "), look);
  }
  if (came === "none") {
    return fine(name, crashes?.carNumber === "SAME" ? T("Блок подушок не записав жодної, і номер авто в ньому збігається.") : T("Блок подушок не записав жодної."));
  }
  const why =
    state.crashOffer === "NOT_IN_DATA"
      ? T("Дані на цьому комп’ютері старіші за це читання.")
      : state.crashOffer !== "READY"
        ? T("Подробиць удару це авто не записує.")
        : came === "unclear"
          ? T("Блок подушок щось записав, але не так, як мало бути в цього авто.")
          : came === "refused"
            ? T("Блок подушок запису не дав.")
            : T("Блок подушок не відповів.");
  if (counted !== undefined) return fine(name, [T("Лічильник ударів у блоці «{block}» порожній.", { block: nameOfBlock(view, counted.ecuFamily) }), why].join(" "));
  return blind(name, why, look);
}

/** How long ago the codes were erased, by the block that remembers it best: the latest time counts. */
const erasedAgo = (past: CarPastSnapshot | null): Told | undefined => toldOf(past, "ERASED_KILOMETRES").sort((a, b) => a.number - b.number)[0];

function erasedTopic({ past, state, faults }: Known): Topic {
  const name = T("Стирання кодів");
  const latest = erasedAgo(past);
  const again = T("Перевірте авто ще раз після довгої пробної поїздки.");
  // Erased by the person at the computer: what was before it nobody can say any more. A clear no block answered may have
  // done its work too, and then the car says that it was just erased.
  const isJust = latest !== undefined && latest.number < 1;
  if ((state.cleared.size > 0 && (latest === undefined || isJust)) || (state.unanswered.size > 0 && isJust)) {
    return blind(name, T("Коди щойно стерто тут, у цій сесії. Коли їх стирали до того, авто вже не каже."), again);
  }
  if (latest !== undefined) {
    const { number: km, ecuFamily } = latest;
    if (km >= MOST_ERASED_KM) return fine(name, T("Коди не стирали щонайменше {km}.", { km: kmText(km) }));
    if (km >= LATELY_KM) return fine(name, T("Востаннє коди стирали {km} тому.", { km: kmText(km) }));
    const warm = toldOf(past, "ERASED_WARM_UPS").find((one) => one.ecuFamily === ecuFamily && one.number < MOST_WARM_UPS);
    const since = faults.filter(({ kept }) => (kept?.first?.kilometresAgo ?? Infinity) <= km).length;
    const words = [
      km < 1
        ? T("Коди стерто щойно: авто відтоді не проїхало й кілометра.")
        : warm === undefined
          ? T("Коди стерто {km} тому.", { km: kmText(km) })
          : warm.number < 1
            ? T("Коди стерто {km} тому, і двигун відтоді ще не прогрівали.", { km: kmText(km) })
            : T("Коди стерто {km} тому, двигун відтоді прогрівали {times}.", { km: kmText(km), times: howOften(warm.number) }),
      since > 0 ? T("За цей час уже записано {codes}.", { codes: codes(since) }) : null,
    ];
    const todo = since > 0 ? T("Інші могли ще не повернутися: перевірте авто знову після довгої пробної поїздки.") : T("Вони могли ще не повернутися: перевірте авто знову після довгої пробної поїздки.");
    return ask(name, words.filter(Boolean).join(" "), todo);
  }
  const tests = past?.ownTests ?? null;
  if (tests === null) return blind(name, T("Коли їх стирали, авто не каже."), again);
  const all = tests.done + tests.left;
  if (tests.left > 0) {
    return ask(name, T("Двигун ще не закінчив {n} із {all} власних перевірок: так буває після стирання кодів або від’єднання акумулятора.", { n: tests.left, all }), again);
  }
  return fine(name, T("Двигун закінчив усі власні перевірки. Після стирання вони починаються знову, тож щойно коди не стирали."));
}

function faultsTopic({ view, faults, state }: Known): Topic {
  const name = T("Несправності");
  const active = faults.filter((fault) => fault.state === "active");
  const cleared = state.cleared.size > 0 ? ` ${T("Після перевірки їх стерто: {list}.", { list: [...state.cleared.keys()].join(", ") })}` : "";
  if (active.length > 0) {
    // Two codes are often called alike, and say it once.
    const texts = [...new Set(active.map(({ text }) => small(text)))].slice(0, 2);
    const more = active.filter(({ text }) => !texts.includes(small(text))).length;
    const words = `${active.length} ${counts(active.length, "активний код", "активні коди", "активних кодів")}: ${texts.join("; ")}${more > 0 ? ` ${T("і ще {n}", { n: more })}` : ""}.`;
    return ask(name, words + cleared, active.length === 1 ? T("Спитайте, чи його вже шукали й що міняли.") : T("Спитайте, чи їх уже шукали й що міняли."));
  }
  if (faults.length > 0) return fine(name, T("Активних зараз немає. Збережених: {n}, вони в подробицях.", { n: faults.length }) + cleared);
  const gave = view.blocks.filter((block) => ANSWERED.has(block.state) && block.state !== "mute").length;
  return gave > 0 ? fine(name, T("У блоках, що відповіли, кодів немає.") + cleared) : blind(name, T("Жоден блок не дав своїх кодів."), T("Увімкніть запалювання й перевірте авто ще раз."));
}

/** What each block holds as the car's number. */
function numbersOf({ past, view }: Known) {
  const its = past?.numbers ?? [];
  const by = (is: string) => its.filter((one) => one.carNumber === is);
  const nameOf = ({ ecuFamily }: { ecuFamily: string }) => nameOfBlock(view, ecuFamily);
  // Of a block that is not on this car nothing is said here.
  const heard = new Set(view.blocks.filter(({ state }) => ANSWERED.has(state)).map(({ id }) => id));
  const withNumber = (list: typeof its): Array<[string, string]> => list.map((one) => [nameOf(one), one.other ?? "—"]);
  return {
    same: by("SAME").map(nameOf),
    others: withNumber(by("ANOTHER")),
    unsettled: withNumber(by("NOT_COMPARED").filter((one) => one.other !== null)),
    untold: by("UNTOLD").filter(({ ecuFamily }) => heard.has(ecuFamily)).map(nameOf),
  };
}

function numberTopic(known: Known): Topic {
  const name = T("Номер авто");
  const { same, others, unsettled } = numbersOf(known);
  const papers = T("Звірте VIN на кузові з паперами.");
  if (others.length > 0) {
    const words =
      others.length === 1
        ? T("Блок «{block}» називає інший VIN: {vin}.", { block: others[0][0], vin: others[0][1] })
        : T("Інший VIN у {n} {where}: {list}.", { n: others.length, where: inBlocks(others.length), list: others.map(([block]) => small(block)).join(", ") });
    return ask(name, words, others.length === 1 ? T("Спитайте, звідки цей блок: його могли зняти з іншого авто.") : T("Спитайте, звідки ці блоки: їх могли зняти з іншого авто."));
  }
  if (unsettled.length > 0) {
    return ask(name, T("Блоки називають різні VIN: {list}.", { list: [...new Set(unsettled.map(([, vin]) => vin))].join(", ") }), papers);
  }
  const { length } = same;
  if (length === 0) return blind(name, T("Жоден блок не назвав VIN."), papers);
  return fine(
    name,
    length === 1
      ? T("VIN назвав один блок. Звірте його з кузовом і паперами.")
      : T("VIN той самий у {n} {where}. Звірте його з кузовом і паперами.", { n: length, where: inBlocks(length) }),
  );
}

const HEAT: ReadonlyArray<readonly [kind: CarPastKind, short: string, name: string]> = [
  ["HOT_COOLANT", W("двигун"), W("Перегрів двигуна")],
  ["HOT_OIL", W("олива двигуна"), W("Перегрів оливи двигуна")],
  ["HOT_GEARBOX", W("коробка передач"), W("Перегрів коробки передач")],
];
/** The highest of a kind, where more than one block counts it. */
const mostOf = (past: CarPastSnapshot | null, kind: CarPastKind): number | null => {
  const its = toldOf(past, kind).map(({ number }) => number);
  return its.length > 0 ? Math.max(...its) : null;
};

function heatTopic({ past }: Known): Topic {
  const name = T("Перегріви");
  const told = HEAT.flatMap(([kind, short]) => {
    const count = mostOf(past, kind);
    return count === null ? [] : [{ short: T(short), count }];
  });
  const hot = told.filter(({ count }) => count > 0);
  if (hot.length > 0) {
    return ask(name, T("Лічильники перегріву не порожні: {list}.", { list: hot.map(({ short, count }) => `${short} ${whole(count)}`).join(", ") }), T("Спитайте, що ремонтували, і перевірте охолодження."));
  }
  if (told.length === HEAT.length) return fine(name, T("Жодного: ні двигун, ні його олива, ні коробка передач не перегрівалися."));
  if (told.length > 0) return fine(name, T("Жодного. Порожні лічильники: {list}.", { list: told.map(({ short }) => short).join(", ") }));
  const isCounted = (past?.readings ?? []).some(({ kind }) => HEAT.some(([one]) => one === kind));
  return blind(name, isCounted ? T("Блок, який їх рахує, числа не дав.") : T("Це авто їх не рахує."), T("Спитайте, чи перегрівався двигун."));
}

function oilTopic({ past }: Known): Topic {
  const name = T("Олива");
  const [oil, service] = [mostOf(past, "OIL_KILOMETRES"), mostOf(past, "SERVICE_KILOMETRES")];
  const changed = oil === null ? null : T("Замінено {km} тому", { km: kmText(oil) });
  if (service !== null && service < 1) {
    return ask(name, [changed === null ? null : `${changed}.`, T("За лічильником авто, час сервісу вже настав.")].filter(Boolean).join(" "), T("Врахуйте сервіс у ціні."));
  }
  if (service !== null) {
    const left = T("до сервісу ще {km}", { km: kmText(service) });
    return fine(name, changed === null ? `${raised(left)}.` : `${changed}, ${left}.`);
  }
  return changed === null ? blind(name, T("Коли її міняли, авто не каже."), T("Попросіть сервісну книжку.")) : fine(name, `${changed}. ${T("Звірте із сервісною книжкою.")}`);
}

const batteryIn = ({ state, view }: Known) => batteryOf(view.blocks, state.order, state.battery, state.batteryVolts ?? state.checkVolts);

function batteryTopic(known: Known): Topic {
  const name = T("Акумулятор");
  const battery = batteryIn(known);
  const by = (id: string) => battery.rows.find((row) => row.id === id && row.n !== null);
  const [charge, drain, days] = [by("4028"), by("4025"), by("4027")];
  // A counter that stands at its end was never begun anew: it says nothing of the age.
  const age = days?.n != null && days.n < FULL_COUNT ? days : undefined;
  const parts = [
    charge === undefined ? null : T("заряд {v}", { v: charge.value }),
    drain === undefined ? null : T("витік на стоянці {v}", { v: drain.value }),
    age?.n == null ? null : T("вік {v}", { v: ageText(age.n) }),
  ].filter((one) => one !== null);
  const tester = T("Перевірте його тестером.");
  if (parts.length === 0) {
    const volts = known.state.batteryVolts ?? known.state.checkVolts;
    return blind(name, volts === null ? T("Свого стану авто не каже.") : T("Заряду й віку авто не каже. Напруга на роз’ємі {v}.", { v: unbroken(voltsText(volts)) }), tester);
  }
  const said = raised(parts.join(", "));
  // An age ends with a dot of its own.
  const words = said.endsWith(".") ? said : `${said}.`;
  if ((charge?.n ?? 100) < CHARGE[0]) return ask(name, words, T("Зарядіть його й перевірте під навантаженням."));
  if ((drain?.n ?? 0) > DRAIN_MA) return ask(name, words, T("Знайдіть, що розряджає його на стоянці."));
  if (age?.grade === "warn") return ask(name, words, T("Перевірте його під навантаженням: він уже відслужив своє."));
  return fine(name, words);
}

/** The timing chain, for an engine whose chain can be measured (ADR-0067): its own line of the sheet, and none for any other. */
function chainTopic({ state }: Known): Topic | null {
  if (state.chainOffer !== "READY") return null;
  const name = T("Ланцюг ГРМ");
  const kept = keptChain(state.chain, state.chainBefore);
  if (kept?.stretch == null) {
    return blind(name, T("Ще не виміряно, наскільки він розтягнувся."), T("Відкрийте «Двигун», заведіть і прогрійте авто: DX виміряє сам."));
  }
  const n = degrees(kept.stretch);
  if (kept.finding === "GOOD") return fine(name, T("У нормі: розтягнення {n}.", { n }));
  const words =
    kept.finding === "STRETCHED"
      ? T("Розтягнувся на {n}: час міняти.", { n })
      : kept.finding === "VALVES"
        ? T("Вал стоїть далеко від свого місця: поршень може дістати клапан.")
        : T("Вал стоїть не так, як має: розтягнення {n}.", { n });
  return ask(name, words, T("Спитайте, чи його міняли, і врахуйте заміну в ціні."));
}

const groundOf = ({ state }: Known) => keptTerrain(state.terrain, state.terrainBefore);

/** On what ground the car was driven, for one that counts it (ADR-0068): its own line of the sheet, and none for any other. */
function terrainTopic(known: Known): Topic | null {
  const { state, view } = known;
  if (state.terrainOffer !== "READY") return null;
  const name = T("Бездоріжжя");
  const told = terrainForBuyer(groundOf(known), goneOf(view, state.mileage));
  if (told === null) return blind(name, T("Блок, що рахує режими їзди, не відповів."), T("Огляньте авто знизу: захист, пороги й важелі."));
  return told.isToAsk ? ask(name, told.words, told.todo) : fine(name, told.words, told.todo);
}

// ------------------------------------------------------------------ the second sheet

function happeningsOf(known: Known): { list: Happening[]; more: number; isAhead: boolean } {
  const { now, dash, past, faults, crashes } = known;
  const byPlace = new Map<number, Fault[]>();
  for (const fault of faults) {
    const km = fault.kept?.first?.kilometres ?? null;
    if (km !== null) byPlace.set(Math.round(km), [...(byPlace.get(Math.round(km)) ?? []), fault]);
  }
  const places = [...byPlace].sort(([a], [b]) => b - a);
  const shown = places.slice(0, EVENTS_OF_CODES);
  const own = crashes === null || crashes.carNumber === "ANOTHER" ? [] : crashes.crashes;
  const written: Array<readonly [km: number, words: string]> = [
    ...countsAhead(known).map(
      ({ km, blocks }) =>
        [km, blocks.length === 1 ? T("Стільки нараховано в блоці «{block}»", { block: blocks[0].name }) : T("Стільки нараховано в блоках: {list}", { list: named(blocks) })] as const,
    ),
    ...own.flatMap((crash) => (crash.odometer === null ? [] : [[crash.odometer, hitInShort(crash)] as const])),
    ...shown.map(
      ([km, its]) =>
        [
          km,
          its.length === 1
            ? T("Записано несправність: {text}", { text: small(its[0].text) })
            : T("Записано {codes}: {list}", { codes: codes(its.length), list: [...its.slice(0, 4).map(({ code }) => code), ...(its.length > 4 ? ["…"] : [])].join(", ") }),
        ] as const,
    ),
  ];
  const isAhead = written.some(([km]) => isAheadOfPanel(km, known));
  const erased = erasedAgo(past)?.number ?? MOST_ERASED_KM;
  const oil = mostOf(past, "OIL_KILOMETRES");
  // Told only by how far back it was. What the panel showed at that hour is known where it agrees with the rest of the car.
  const back = [
    ...(erased < MOST_ERASED_KM ? [[erased, T("Стерто коди несправностей")] as const] : []),
    ...(oil === null ? [] : [[oil, T("Замінено оливу двигуна")] as const]),
  ];
  if (now === null || written.length + back.length === 0) return { list: [], more: 0, isAhead: false };
  const all: Array<{ km: number; what: Happening }> = [
    ...written.map(([km, words]) => ({ km, what: { when: kmText(km), words, place: isAheadOfPanel(km, known) ? ("AHEAD" as const) : ("BEFORE" as const) } })),
    ...back
      .filter(([km]) => km <= now)
      .map(([km, words]) => ({ km: now - km, what: { when: isAhead ? T("{km} тому", { km: kmText(km) }) : kmText(now - km), words, place: "BEFORE" as const } })),
    { km: now, what: { when: kmText(now), words: dash === null ? T("У пам’яті блоків зараз") : T("На панелі приладів зараз"), place: "NOW" } },
  ];
  // The panel stands over everything that is not farther than it, a few kilometres more or not.
  const rank = { AHEAD: 0, NOW: 1, BEFORE: 2 };
  return {
    list: all.sort((a, b) => rank[a.what.place] - rank[b.what.place] || b.km - a.km).map(({ what }) => what),
    more: places.slice(EVENTS_OF_CODES).reduce((sum, [, its]) => sum + its.length, 0),
    isAhead,
  };
}

function mileagesOf(known: Known): Buying["mileages"] {
  const { dash, rows } = known;
  const all: Array<[string, string, string]> = dash === null ? [] : [[dash.block.name, mileText(dash), "—"]];
  const apart = rows.filter((row) => Math.abs(aheadOf(row, known)) >= 1).sort((a, b) => aheadOf(b, known) - aheadOf(a, known));
  for (const row of apart) {
    const by = aheadOf(row, known);
    all.push([row.block.name, mileText(row), unbroken(`${by > 0 ? "+" : "−"}${whole(Math.abs(by))} ${unitText(row.unit)}`)]);
  }
  const same = rows.filter((row) => !apart.includes(row));
  if (same.length > 0) {
    const { length } = same;
    const name = length === 1 ? same[0].block.name : all.length > 0 ? T("Ще {n} {blocks}", { n: length, blocks: counts(length, "блок", "блоки", "блоків") }) : named(same.map(({ block }) => block));
    all.push([raised(name), mileText(same[0]), "0"]);
  }
  return all;
}

function countedOf(known: Known): Buying["counted"] {
  const { past } = known;
  const out: Array<[string, string]> = [];
  for (const [kind, , name] of HEAT) {
    const count = mostOf(past, kind);
    if (count !== null) out.push([T(name), whole(count)]);
  }
  const filter = mostOf(past, "FILTER_KILOMETRES");
  if (filter !== null) out.push([T("Сажовий фільтр очищався"), T("{km} тому", { km: kmText(filter) })]);
  const lamp = mostOf(past, "LAMP_KILOMETRES");
  // The number stays when the lamp has gone out: it is no word on whether it is lit now.
  if (lamp !== null && lamp > 0) out.push([T("Проїхано з лампою двигуна"), kmText(lamp)]);
  const changes = batteryIn(known).rows.find((row) => row.id === "4020");
  if (changes !== undefined) out.push([T("Заміну акумулятора записано"), howOften(Number(changes.value.replace(/\D/g, "")))]);
  return out;
}

const momentText = (moment: { kilometres: number | null; atUnixMs: number | null } | null | undefined): string =>
  moment == null ? "—" : moment.kilometres !== null ? kmText(moment.kilometres) : moment.atUnixMs !== null ? dayShort(new Date(moment.atUnixMs)) : "—";

/** A block that is on the car, by its own answer or by what is known of it, and gave nothing. */
const UNREAD: ReadonlySet<Block["state"]> = new Set(["must", "in", "bus", "fail", "gate", "notread"]);

/** The report as the car's blocks have made it. */
export function buyingOf(state: SessionState, view: View): Buying {
  const known = knownOf(state, view);
  const { dash, crashes, faults } = known;
  const { same, others, unsettled, untold } = numbersOf(known);
  const answered = view.blocks.filter((block) => ANSWERED.has(block.state)).length;
  const unread = view.blocks.filter((block) => UNREAD.has(block.state) && block.presence !== "out");
  const { list, more, isAhead } = happeningsOf(known);
  return {
    topics: [mileageTopic, crashTopic, erasedTopic, faultsTopic, numberTopic, heatTopic, oilTopic, batteryTopic, chainTopic, terrainTopic].flatMap((of) => of(known) ?? []),
    dash: dash === null ? null : mileText(dash),
    answered,
    known: answered + unread.length,
    happenings: list,
    moreCodes: more,
    isAhead,
    mileages: mileagesOf(known),
    hits: crashes === null || crashes.carNumber === "ANOTHER" ? [] : crashes.crashes.map(factsOfHit),
    codes: faults.map((fault) => ({
      block: nameOfBlock(view, fault.block),
      code: fault.code,
      text: fault.text,
      first: momentText(fault.kept?.first),
      last: momentText(fault.kept?.last),
      state: fault.state,
    })),
    same,
    others: [...others, ...unsettled],
    untold,
    counted: countedOf(known),
    unread: unread.map(({ name }) => small(name)),
  };
}
