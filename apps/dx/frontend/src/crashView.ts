import type { CarPastSnapshot, Crash, CrashFired, CrashFrom, CrashMoment, CrashPart, CrashRecords, CrashRecordSnapshot, CrashSeat } from "./contracts.generated";
import { unitWord } from "./liveView";
import { listed } from "./sayings";
import type { Figures } from "./sessionsView";
import { NONE, NOTHING, unbroken, type Fact, type Order, type Tile, type Todo } from "./trialView";
import { counts, fixed, raised, small, T, unit, W, whole } from "./words";

/** What «Аварії» say of the hits the airbags' block remembers (ADR-0060). */

type Seen = CrashRecordSnapshot | "failed" | null;

/** What the reading has come to: the page is one of these. */
type Came = "reading" | "failed" | "silent" | "refused" | "unclear" | "none" | "crash";

const cameOf = ({ records, crashes }: CrashRecords): Exclude<Came, "reading" | "failed"> => {
  if (crashes.length > 0) return "crash";
  if (records.includes("NOT_UNDERSTOOD")) return "unclear";
  if (records.some((one) => one === "NO_ANSWER" || one === "WAITING")) return "silent";
  // One that is not given may be the one with the crash in it.
  return records.includes("REFUSED") ? "refused" : "none";
};
/** Nothing is asked of a block without a cable: that snapshot has not even begun. */
const stateOf = (seen: Seen): Came =>
  seen === "failed" || seen?.state === "IDLE" ? "failed" : seen === null || seen.state === "RUNNING" ? "reading" : cameOf(seen.told);

/** The car left while its block was being asked: what it had not said by then it has not answered. */
export const unanswered = (seen: Seen): Seen =>
  seen === null || seen === "failed" || seen.state !== "RUNNING"
    ? seen
    : { ...seen, state: "FINISHED", told: { ...seen.told, records: seen.told.records.map((one) => (one === "WAITING" ? "NO_ANSWER" : one)) } };

/** What the history keeps is the last reading in which the block has said something: one it was silent to takes nothing from it. */
export const keptCrashes = (seen: Seen, before: CrashRecords | null): CrashRecords | null =>
  seen === null || seen === "failed" || ["reading", "failed", "silent"].includes(stateOf(seen)) ? before : seen.told;
/** Whether what it has brought tells how somebody drove, or may: what cannot be read may be a crash too. */
export const mayTellOfCrash = (seen: Seen): boolean => ["crash", "unclear"].includes(stateOf(seen));

/** Whether another block has said, asked of the car's past, that there was a crash (ADR-0062). */
export const tellsOfCrash = ({ readings }: CarPastSnapshot): boolean => readings.some(({ kind, number }) => (kind === "CRASH" || kind === "CRASHES") && (number ?? 0) > 0);

/**
 * The hits as they are chosen between: the older one first; the last one is open until another is pressed. None before the
 * whole of the block's memory is here: the second of them would take the place of the first under the reader's eyes.
 */
export const crashesOf = (seen: Seen): Crash[] => (seen === null || seen === "failed" || seen.state === "RUNNING" ? [] : [...seen.told.crashes].reverse());
export const chosenOf = (crashes: readonly Crash[], at: number | null): Crash | undefined => crashes[at ?? crashes.length - 1] ?? crashes.at(-1);

// ------------------------------------------------------------------ words of one hit

const SIDES: Record<CrashFrom, string> = {
  FRONT: W("спереду"),
  FRONT_LEFT: W("спереду ліворуч"),
  FRONT_RIGHT: W("спереду праворуч"),
  LEFT: W("з лівого боку"),
  RIGHT: W("з правого боку"),
  REAR: W("ззаду"),
  REAR_LEFT: W("ззаду ліворуч"),
  REAR_RIGHT: W("ззаду праворуч"),
};
/** Where to look because of it. */
const BODY: Record<CrashFrom, string> = {
  FRONT: W("Кузов спереду."),
  FRONT_LEFT: W("Кузов спереду ліворуч."),
  FRONT_RIGHT: W("Кузов спереду праворуч."),
  LEFT: W("Кузов з лівого боку."),
  RIGHT: W("Кузов з правого боку."),
  REAR: W("Кузов ззаду: підлогу, бампер, кришку."),
  REAR_LEFT: W("Кузов ззаду ліворуч."),
  REAR_RIGHT: W("Кузов ззаду праворуч."),
};
/** The same of either of two. */
const bodyOf = (from: CrashFrom, isAlone: boolean): string => (from === "REAR" && !isAlone ? T("Кузов ззаду.") : T(BODY[from]));
const isFromTheFront = (from: CrashFrom | null): boolean => from !== null && from.startsWith("FRONT");

const PARTS: Record<CrashPart, string> = {
  DRIVER_BELT: W("Пасок водія"),
  PASSENGER_BELT: W("Пасок пасажира"),
  REAR_LEFT_BELT: W("Задній лівий пасок"),
  REAR_RIGHT_BELT: W("Задній правий пасок"),
  DRIVER_AIRBAG: W("Подушка водія"),
  PASSENGER_AIRBAG: W("Подушка пасажира"),
  DRIVER_KNEE_AIRBAG: W("Колінна подушка"),
  LEFT_SIDE_AIRBAG: W("Ліва бічна подушка"),
  RIGHT_SIDE_AIRBAG: W("Права бічна подушка"),
  LEFT_CURTAIN: W("Ліва шторка"),
  RIGHT_CURTAIN: W("Права шторка"),
  STEERING_COLUMN: W("Кермова колонка"),
  BONNET: W("Капот"),
};
const isBelt = (part: CrashPart): boolean => part.endsWith("_BELT");
export const partName = (part: CrashPart): string => T(PARTS[part]);

const SEATS: Record<CrashSeat, string> = {
  DRIVER: W("водій"),
  PASSENGER: W("пасажир спереду"),
  REAR_LEFT: W("пасажир ззаду ліворуч"),
  REAR_MIDDLE: W("пасажир ззаду посередині"),
  REAR_RIGHT: W("пасажир ззаду праворуч"),
};

const speedText = (value: number): string => unbroken(`${whole(value)} ${unitWord("kph")}`);
/** 0,12 с. */
const secondsText = (seconds: number, digits: number): string => unbroken(`${fixed(seconds, digits)} ${T("с")}`);
const stands = (speed: number | null): boolean => speed !== null && Math.round(speed) === 0;

/** The last of the moments is the hit itself. */
const atTheHit = ({ moments }: Crash): CrashMoment | undefined => moments.at(-1);

/** In small letters, for a line and for a tile. */
function outcomeText({ outcome, fired }: Crash): string {
  if (outcome === "AIRBAGS") return T("подушки спрацювали");
  if (outcome === "UNTOLD") return T("про подушки не вказано");
  return outcome === "OTHERS" && isOnlyBelts(fired) ? T("спрацювали лише паски") : T("подушки не спрацювали");
}
const isOnlyBelts = (fired: readonly CrashFired[] | null): boolean => fired !== null && fired.length > 0 && fired.every(({ part }) => isBelt(part));

/** The hit's side, as the picture's title. */
export const sideText = ({ from }: Crash): string => (from === null ? T("Удар: бік не вказано") : T("Удар {side}", { side: T(SIDES[from]) }));
/** And how hard it was. */
export function forceText({ change, within }: Crash): string {
  if (change === null) return T("силу удару не вказано");
  const v = speedText(change);
  return within === null || within === 0 ? T("швидкість змінилася на {v}", { v }) : T("за {s} швидкість змінилася на {v}", { s: secondsText(within / 1000, 2), v });
}

/** Who was fastened, by what the block says of the belts; of a seat with nobody in it nothing is said. */
export function beltsText({ belts }: Crash): string {
  const on = belts.filter(({ isOn }) => isOn === true).map(({ seat }) => T(SEATS[seat]));
  const driver = belts.find(({ seat }) => seat === "DRIVER");
  const said = on.length === 0 ? null : on.length === 1 ? T("Пристебнутий: {list}", { list: on[0] }) : T("Пристебнуті: {list}", { list: listed(on) });
  const loose = driver?.isOn === false ? T("Водій не пристебнутий") : null;
  return [said, loose].filter((one) => one !== null).join(". ");
}

const agoText = (ignitions: number): string => `${unbroken(whole(ignitions))} ${counts(ignitions, "увімкнення тому", "увімкнення тому", "увімкнень тому")}`;
export interface RecordKey {
  name: string;
  note: string;
}
/** The keys the hits are chosen by: where each was, and when; two of one trip have a number in place of the time, for which of them was first is not said. */
export function recordKeys(seen: Seen): RecordKey[] {
  const isOneTrip = seen !== null && seen !== "failed" && seen.told.oneTrip;
  return crashesOf(seen).map((crash, at) => {
    const side = crash.from === null ? null : raised(T(SIDES[crash.from]));
    if (isOneTrip) return { name: `${at + 1} · ${side ?? T("Бік не вказано")}`, note: outcomeText(crash) };
    return { name: side ?? raised(outcomeText(crash)), note: crash.ignitions === null ? T("коли, не вказано") : agoText(crash.ignitions) };
  });
}

// ------------------------------------------------------------------ the four numbers over the page

export function tilesOfCrashes(seen: Seen, at: number | null): Tile[] {
  const came = stateOf(seen);
  const crashes = crashesOf(seen);
  const crash = chosenOf(crashes, at);
  const blank = (words: string, count = NONE, of = words): Tile[] => [
    { title: T("Аварії"), figure: count, words: of },
    { title: T("Удар"), figure: NONE, words },
    { title: T("Перед ударом"), figure: NONE, words },
    { title: T("Коли"), figure: NONE, words },
  ];
  if (came === "none") {
    const isOwn = seen !== null && seen !== "failed" && seen.told.carNumber !== "ANOTHER";
    return blank(T("не було"), "0", isOwn ? T("блок подушок не записав жодної") : T("у цьому блоці жодної"));
  }
  if (crash === undefined) return blank(came === "reading" ? T("зчитую") : came === "unclear" ? T("запис не зрозумілий") : T("не прочитано"));
  const hit = atTheHit(crash);
  const speed = hit?.speed ?? null;
  const brake = hit?.brake ?? null;
  const drove = stands(speed) ? T("авто стояло") : brake === null ? T("про гальмо не вказано") : brake ? T("водій гальмував") : T("водій не гальмував");
  const isLast = crash.ignitions === 0;
  return [
    { title: T("Аварії"), figure: String(crashes.length), words: seen !== null && seen !== "failed" && seen.told.oneTrip ? T("удари за одну поїздку") : howMany(crashes) },
    { title: T("Удар"), figure: crash.change === null ? NONE : speedText(crash.change), words: crash.from === null ? T("бік не вказано") : T(SIDES[crash.from]) },
    { title: T("Перед ударом"), figure: speed === null ? NONE : speedText(speed), words: hit === undefined ? T("не вказано") : drove },
    {
      title: T("Коли"),
      figure: crash.ignitions === null ? NONE : whole(crash.ignitions),
      words:
        crash.ignitions === null
          ? T("не вказано")
          : isLast
            ? T("запалювання відтоді не вимикали")
            : counts(crash.ignitions, "увімкнення запалювання тому", "увімкнення запалювання тому", "увімкнень запалювання тому"),
    },
  ];
}

function howMany(crashes: readonly Crash[]): string {
  if (crashes.length === 1) return outcomeText(crashes[0]);
  const withAirbags = crashes.filter(({ outcome }) => outcome === "AIRBAGS").length;
  if (withAirbags === crashes.length) return T("в обох спрацювали подушки");
  if (withAirbags > 0) return T("в одній спрацювали подушки");
  return crashes.some(({ outcome }) => outcome === "UNTOLD") ? T("про подушки не вказано") : T("подушки не спрацювали");
}

// ------------------------------------------------------------------ the seconds before it

/** A whole number a scale may end at: its half is one too. */
const TOPS = [20, 40, 60, 80, 100, 120, 160, 200, 240, 300, 400];
/** A moment along the chart and down from its top, in per cent. */
export interface Dot {
  x: number;
  y: number;
  speed: number;
}
export interface Chart {
  /** What the scale of the speed runs to. */
  top: number;
  /** The moments whose speed is said, one after another; the line breaks where one is not. */
  lines: ReadonlyArray<readonly Dot[]>;
  /** The first of them and the last have their figure, over the line or under it, where the line leaves it room. */
  figures: ReadonlyArray<Dot & { isOver: boolean; isLast: boolean }>;
  /** While the pedal was pressed: from, how long and how far, in per cent. */
  gas: readonly Strip[] | null;
  brake: readonly Strip[] | null;
  /** The whole seconds before the hit, and the hit. */
  marks: ReadonlyArray<{ x: number; words: string }>;
  /** The same in words, for one who does not see it. */
  words: string;
}
export interface Strip {
  x: number;
  width: number;
  height: number;
}

/** None where the record says no moments at all. */
export function chartOf(crash: Crash): Chart | null {
  const { moments } = crash;
  const span = moments[0]?.before ?? 0;
  const speeds = moments.flatMap(({ speed }) => (speed === null ? [] : [speed]));
  if (moments.length < 2 || span <= 0) return null;
  const x = (before: number) => 100 - (before * 100) / span;
  const highest = Math.max(0, ...speeds);
  const top = TOPS.find((one) => one >= highest) ?? Math.ceil(highest / 100) * 100;
  // What a moment says holds until the next one says otherwise; the hit itself is a line.
  const strips = (of: (moment: CrashMoment) => number | null): Strip[] | null =>
    moments.every((moment) => of(moment) === null)
      ? null
      : moments.flatMap((moment, at) => {
          const height = of(moment) ?? 0;
          const from = at === moments.length - 1 ? 98 : x(moment.before);
          const to = at === moments.length - 1 ? 100 : x(moments[at + 1].before);
          return height > 0 ? [{ x: from, width: to - from, height: Math.max(12, Math.min(100, height)) }] : [];
        });
  const [first, last] = [speeds[0], speeds.at(-1)];
  const lines: Dot[][] = [];
  moments.forEach(({ before, speed }, at) => {
    if (speed === null) return;
    const dot = { x: x(before), y: 100 - (speed * 100) / top, speed };
    if (at > 0 && moments[at - 1].speed !== null) lines[lines.length - 1].push(dot);
    else lines.push([dot]);
  });
  const dots = lines.flat();
  const [begins, ends, before] = [dots[0], dots.at(-1), dots.at(-2)];
  const figures = [
    ...(begins === undefined ? [] : [{ ...begins, isOver: begins.y > 25, isLast: false }]),
    // Over the last one where the line climbs to it, or where there is no room under it.
    ...(ends === undefined || before === undefined ? [] : [{ ...ends, isOver: ends.y > 80 || (before.y > ends.y && ends.y > 20), isLast: true }]),
  ];
  return {
    top,
    lines,
    figures,
    gas: strips(({ pedal }) => pedal),
    brake: strips(({ brake }) => (brake === null ? null : brake ? 100 : 0)),
    marks: [
      ...Array.from({ length: Math.floor(span) }, (_, at) => Math.floor(span) - at).map((second) => ({
        x: x(second),
        words: second === Math.floor(span) ? unbroken(`−${second} ${T("с")}`) : `−${second}`,
      })),
      { x: 100, words: T("удар") },
    ],
    words:
      first === undefined || last === undefined
        ? T("Швидкості запис не каже.")
        : [T("За {s} до удару {a}, в мить удару {b}.", { s: secondsText(span, 0), a: speedText(first), b: speedText(last) }), brakeText(moments)].filter(Boolean).join(" "),
  };
}

/** What the driver did with the brake, in a sentence; nothing where the record does not say. */
function brakeText(moments: readonly CrashMoment[]): string | null {
  const last = moments.at(-1);
  if (last === undefined || last.brake === null) return null;
  if (!last.brake) return moments.some(({ brake }) => brake === true) ? T("Перед самим ударом гальмо було відпущене.") : T("Водій не гальмував.");
  let since = moments.length - 1;
  while (since > 0 && moments[since - 1].brake === true) since -= 1;
  const { before } = moments[since];
  if (before === 0) return T("Водій натиснув гальмо в останню мить.");
  if (since === 0) return T("Водій гальмував усі {s} до удару.", { s: secondsText(before, Number.isInteger(before) ? 0 : 1) });
  return before === 1 ? T("Останню секунду водій гальмував.") : T("Останні {s} водій гальмував.", { s: secondsText(before, Number.isInteger(before) ? 0 : 1) });
}

// ------------------------------------------------------------------ whose the block is, and what else it says

/** Both stand there from the start: what is not known yet is being read. */
export function factsOfCrashes(seen: Seen): readonly [whose: Fact, held: Fact] {
  const isReading = stateOf(seen) === "reading";
  const { carNumber, faults } = seen === null || seen === "failed" ? { carNumber: "WAITING", faults: null } : seen.told;
  const whose = (): Fact => {
    if (carNumber === "SAME") return { mark: "GOOD", words: T("Блок подушок від цього авто"), note: T("номер авто в ньому збігається") };
    if (carNumber === "ANOTHER") return { mark: "BAD", words: T("Блок подушок від іншого авто"), note: T("номер авто в ньому інший") };
    const note = carNumber === "WAITING" && isReading ? T("зчитую…") : carNumber === "UNTOLD" ? T("цей блок його не каже") : T("порівняти не вдалося");
    return { mark: "WAITING", words: T("Номер авто в блоці подушок"), note };
  };
  const held = (): Fact => {
    if (faults === null) return { mark: "WAITING", words: T("Коди в блоці подушок"), note: isReading ? T("зчитую…") : T("блок не каже") };
    if (faults === 0) return { mark: "GOOD", words: T("Кодів у блоці подушок немає"), note: null };
    return { mark: "BAD", words: T("Кодів у блоці подушок: {n}", { n: faults }), note: T("вони серед несправностей") };
  };
  return [whose(), held()];
}

/** What stands where the airbags that went off would: in the same place whatever is known, so that nothing moves when it is. */
export function firedText(seen: Seen, crash: Crash | undefined): string {
  if (crash !== undefined) return crash.fired === null ? T("Запис цього не каже.") : T("Нічого: ні подушки, ні паски.");
  const came = stateOf(seen);
  if (came === "reading") return T("Зчитую…");
  if (came !== "none" || seen === null || seen === "failed") return T("Невідомо.");
  return seen.told.carNumber === "ANOTHER" ? T("Про це авто блок не знає: він від іншого.") : T("За записом нічого: ні подушки, ні паски.");
}
/** Nothing is written of a crash: what would be, or, till that is known, what is. */
export const wouldText = (seen: Seen): string => (stateOf(seen) === "none" ? T("Що записав би блок подушок") : T("Що записує блок подушок"));

// ------------------------------------------------------------------ what it means, and what to look at

const result = (more: Partial<Order>): Order => ({ ...NOTHING, head: T("Підсумок"), ...more });
const toCheck = (steps: string[], faults: number | null): Todo => ({
  title: T("Що перевірити"),
  text: null,
  steps,
  page: faults !== null && faults > 0 ? "faults" : null,
  hasReport: "BRIEF",
});

export function orderOfCrashes(seen: Seen): Order {
  const came = stateOf(seen);
  if (came === "reading") return result({ big: T("Читаю пам’ять блока подушок"), text: T("Запис великий, зачекайте трохи. Запалювання не вимикайте.") });
  if (came === "failed" || seen === null || seen === "failed") {
    return result({ big: T("Прочитати не вдалося"), text: T("Перевірте кабель і запалювання та натисніть «Повторити».") });
  }
  const { crashes, records, carNumber, oneTrip, faults } = seen.told;
  if (came === "silent") {
    return result({ big: T("Блок подушок не відповів"), text: T("Увімкніть запалювання і натисніть «Повторити».") });
  }
  if (came === "refused") {
    return result({
      big: T("Блок запису не дає"),
      text: T("На запит він відповів відмовою. Чи були в авто аварії, звідси не видно."),
      todo: [toCheck([T("Спитайте про ремонт."), T("Огляньте кузов і подушки.")], faults)],
    });
  }
  if (came === "unclear") {
    return result({
      big: T("Запис не зрозумілий"),
      text: T("Блок подушок щось записав, але не так, як мало бути в цього авто. Чи була це аварія, DX не скаже."),
      todo: [{ title: T("Допоможіть його розібрати"), text: T("Відкрийте звіт, поставте позначку біля запису про аварію, збережіть файл сесії й надішліть його нам."), steps: [], page: null, hasReport: true }],
    });
  }
  // Of another car's crashes it tells, and of this one's it knows nothing.
  if (carNumber === "ANOTHER") {
    return result({
      big: T("Блок від іншого авто"),
      text:
        crashes.length > 0
          ? T("Записане в ньому сталося з тією машиною. Про аварії цієї він нічого не знає.")
          : T("Він зберігає пам’ять тієї машини. Про аварії цієї він нічого не знає."),
      todo: [toCheck([T("Спитайте, чому блок міняли."), T("Огляньте кузов і подушки.")], faults)],
    });
  }
  if (came === "none") {
    const trust = T("Порожньо буде й після легкого удару, і в новому блоці, поставленому після аварії. Спитайте про ремонт і огляньте кузов.");
    return result({
      big: T("Аварій не записано"),
      text: T("Блок подушок пам’ятає два удари, навіть такі, де подушки не спрацювали. Тут немає жодного."),
      todo: [
        {
          title: T("Чи можна цьому вірити?"),
          text: carNumber === "SAME" ? `${T("Номер авто в блоці збігається.")} ${trust}` : trust,
          steps: [],
          page: faults !== null && faults > 0 ? "faults" : null,
          hasReport: "BRIEF",
        },
      ],
    });
  }
  // One of the two may hold a crash of its own that is not seen here.
  const foot = records.some((one) => one !== "READ" && one !== "NOTHING") ? T("Другий запис блока прочитати не вдалося.") : null;
  const bodies = [...new Set(crashesOf(seen).flatMap(({ from }) => (from === null ? [] : [bodyOf(from, crashes.length === 1)])))];
  const looks = bodies.length > 0 ? bodies : [T("Кузов з усіх боків.")];
  const hasFired = crashes.some(({ outcome, fired }) => outcome === "AIRBAGS" || outcome === "OTHERS" || (fired?.length ?? 0) > 0);
  if (crashes.length > 1) {
    return result({
      big: oneTrip ? T("Два удари за поїздку") : T("Дві аварії"),
      text: oneTrip
        ? T("Між ними запалювання не вимикали: це могла бути й одна аварія. Пам’ять блока заповнена, такий блок міняють на новий.")
        : T("Пам’ять блока заповнена, його міняють на новий."),
      todo: [toCheck([...(hasFired ? [T("Чи замінено подушки, паски й блок.")] : []), ...looks], faults)],
      foot,
    });
  }
  const [crash] = crashes;
  const { outcome } = crash;
  const steps =
    outcome === "AIRBAGS"
      ? [T("Чи замінено подушки, паски й сам блок подушок."), ...looks, T("Чи гасне лампа подушок після запуску.")]
      : hasFired
        ? [T("Чи замінено паски, що спрацювали."), ...looks, T("Чи гасне лампа подушок після запуску.")]
        : [...looks, T("Чи рівно сидять двері, капот і кришка.")];
  return result({
    big:
      outcome === "AIRBAGS"
        ? T("Подушки спрацювали")
        : outcome === "UNTOLD"
          ? T("Удар записано")
          : isOnlyBelts(crash.fired)
            ? T("Спрацювали лише паски")
            : T("Удар без подушок"),
    text: toldOf(crash),
    todo: [toCheck(steps, faults)],
    foot,
  });
}

/** The hit in a few sentences. */
function toldOf(crash: Crash): string {
  const { from, outcome, moments, isComplete, odometer } = crash;
  const hit = atTheHit(crash);
  const side = from === null ? null : T(SIDES[from]);
  const speed = hit?.speed ?? null;
  const lines: Array<string | null> = [];
  if (stands(speed)) {
    const isHeld = hit?.brake === true;
    lines.push(
      side === null
        ? isHeld
          ? T("Авто стояло на гальмі, коли його вдарили.")
          : T("Авто стояло, коли його вдарили.")
        : isHeld
          ? T("Авто стояло на гальмі, і в нього в’їхали {side}.", { side })
          : T("Авто стояло, і в нього в’їхали {side}.", { side }),
    );
  } else {
    if (speed !== null) {
      const v = speedText(speed);
      lines.push(
        side === null
          ? T("Удар стався на швидкості {v}.", { v })
          : isFromTheFront(from)
            ? T("Авто вдарилося {side} на швидкості {v}.", { side, v })
            : T("Авто отримало удар {side} на швидкості {v}.", { side, v }),
      );
    }
    lines.push(brakeText(moments));
  }
  if (outcome === "NOTHING") lines.push(T("Блок вирішив, що подушки не потрібні."));
  if (outcome === "UNTOLD") lines.push(T("Чи спрацювали подушки, запис не каже."));
  if (crash.rolledOver) lines.push(T("Авто перевернулося."));
  if (odometer !== null) lines.push(T("Пробіг тоді: {km}.", { km: unbroken(`${whole(odometer)} ${unit("km")}`) }));
  if (!isComplete) lines.push(T("Запис неповний: блок не встиг його дописати."));
  return lines.filter((one) => one !== null).join(" ");
}

// ------------------------------------------------------------------ what the history and the report say of it

const lineOf = (crash: Crash): string =>
  [
    outcomeText(crash),
    crash.from === null ? T("бік не вказано") : sideText(crash).toLowerCase(),
    crash.rolledOver ? T("авто перевернулося") : null,
    crash.ignitions === null ? null : agoText(crash.ignitions),
  ]
    .filter((one) => one !== null)
    .join(", ");
/** What the block has told, in a line. */
export function endOfCrashes(kept: CrashRecords | null): string | null {
  if (kept === null) return null;
  const came = cameOf(kept);
  if (came === "silent") return null;
  const said =
    came === "crash"
      ? kept.crashes.map(lineOf).join("; ")
      : came === "none"
        ? T("аварій не записано")
        : came === "unclear"
          ? T("запис не зрозумілий")
          : T("блок запису не дає");
  return kept.carNumber === "ANOTHER" ? `${said}; ${T("блок подушок від іншого авто")}` : said;
}

/** Every hit in a column of its own, the newest first: for the one who is to judge of the car by the report. */
export function figuresOfCrashes(kept: CrashRecords | null): Figures | undefined {
  if (kept === null || kept.crashes.length === 0) return undefined;
  const { crashes } = kept;
  const line = (name: string, of: (crash: Crash) => string): string[] => [name, ...crashes.map(of)];
  const all = (words: Array<string | null>, between: string): string => words.filter((one) => one !== null).join(between);
  return {
    // Two of one trip were as long ago as each other: a column goes by its first words.
    head: line(T("Коли"), (crash) => `${crashes.length > 1 ? `${crashes.indexOf(crash) + 1} · ` : ""}${crash.ignitions === null ? T("не вказано") : agoText(crash.ignitions)}`),
    lines: [
      line(T("Удар"), (crash) => all([crash.change === null ? null : speedText(crash.change), crash.from === null ? T("бік не вказано") : T(SIDES[crash.from])], ", ")),
      line(T("Перед ударом"), (crash) => {
        const speed = atTheHit(crash)?.speed ?? null;
        return all([speed === null ? null : speedText(speed), brakeText(crash.moments)], ". ") || T("не вказано");
      }),
      line(T("Що спрацювало"), ({ fired }) =>
        fired === null ? T("не вказано") : fired.map(({ part, after }) => `${partName(part)} ${millisText(after)}`).join(", ") || T("нічого"),
      ),
      line(T("Паски"), (crash) => beltsText(crash) || T("не вказано")),
    ],
    isSaid: true,
  };
}

/** 14 мс: from the beginning of the hit. */
export const millisText = (after: number): string => unbroken(`${whole(after)} ${T("мс")}`);

// ------------------------------------------------------------------ what the report before buying says of it (ADR-0062)

const atKilometres = ({ odometer }: Crash): string | null => (odometer === null ? null : T("на {km}", { km: unbroken(`${whole(odometer)} ${unit("km")}`) }));
/** What went off, in small letters. */
function firedWords(crash: Crash): string {
  if (crash.outcome !== "AIRBAGS") return outcomeText(crash);
  return crash.fired?.some(({ part }) => isBelt(part)) ? T("спрацювали подушки й паски") : T("спрацювали подушки");
}
const hitWord = (crash: Crash): string => (crash.from === null ? T("Удар") : sideText(crash));

/** The hit as one event among others: whence it came, and what went off. */
export const hitInShort = (crash: Crash): string => `${hitWord(crash)}, ${firedWords(crash)}`;

/** The hit in a sentence. */
export function hitSentence(crash: Crash): string {
  const { change, ignitions, rolledOver } = crash;
  const at = atKilometres(crash);
  const rest = [
    at === null && ignitions !== null ? agoText(ignitions) : null,
    change === null ? null : forceText(crash),
    rolledOver ? T("авто перевернулося") : null,
    firedWords(crash),
  ];
  return `${[hitWord(crash), at].filter(Boolean).join(" ")}: ${rest.filter(Boolean).join(", ")}.`;
}

/** What a buyer looks at because of the hits. */
export function lookAfterHits(crashes: readonly Crash[]): string {
  if (crashes.some(({ outcome }) => outcome === "AIRBAGS")) return T("Перевірте, чи замінено подушки, паски й сам блок подушок.");
  if (crashes.some(({ fired }) => (fired?.length ?? 0) > 0)) return T("Перевірте, чи замінено те, що спрацювало, і огляньте кузов.");
  return crashes.some(({ from }) => from === null) ? T("Огляньте кузов з усіх боків і спитайте про ремонт.") : T("Огляньте кузов із боку удару й спитайте про ремонт.");
}

/** Everything the record says of a hit, name by name. */
export function factsOfHit(crash: Crash): Array<[name: string, value: string]> {
  const { change, from, within, moments, fired, ignitions } = crash;
  const all = (words: Array<string | null>, between: string): string => words.filter(Boolean).join(between) || T("не вказано");
  const speed = atTheHit(crash)?.speed ?? null;
  const force = change === null ? null : within === null || within === 0 ? speedText(change) : T("{v} за {s}", { v: speedText(change), s: secondsText(within / 1000, 2) });
  return [
    [T("Коли"), all([atKilometres(crash), ignitions === null ? null : unbroken(agoText(ignitions))], ", ")],
    [T("Удар"), all([from === null ? null : T(SIDES[from]), force], ", ")],
    [T("Перед ударом"), all([speed === null ? null : speedText(speed), brakeText(moments)], ". ")],
    [T("Що спрацювало"), fired === null ? T("не вказано") : fired.map(({ part }) => small(partName(part))).join(", ") || T("нічого")],
    [T("Паски"), small(beltsText(crash)) || T("не вказано")],
  ];
}

/** Whether the airbags' block has told of its records, and what it came to. */
export const cameOfCrashes = (kept: CrashRecords | null): "none" | "crash" | "silent" | "refused" | "unclear" => (kept === null ? "silent" : cameOf(kept));
