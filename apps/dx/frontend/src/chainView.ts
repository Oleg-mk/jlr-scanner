import type { CheckReading, KeptTimingChain, TimingChainSnapshot } from "./contracts.generated";
import { goneOf } from "./mileageTable";
import { engineBlockOf, unitText } from "./sayings";
import type { SessionState } from "./session";
import type { Figures, Sess } from "./sessionsView";
import { figureOf, markOf, mileageTile, NONE, NOTHING, unbroken, type Fact, type Order, type Tile, type Todo } from "./trialView";
import type { Fault, View } from "./view";
import { day, fixed, small, T, whole } from "./words";

/**
 * SDD's check of an engine's timing chain (ADR-0067), told as the drawing the owner approved tells it («Так, будуємо»,
 * 2027-01-02): how far the chain has stretched, how far the camshaft stands from where it was set, both against their limits,
 * and how the first has grown from session to session. The core waits for a warm engine, reads two angles and judges them; here
 * is how that is said.
 */

/** 3,4°. */
export const degrees = (value: number): string => `${fixed(value, 1)}°`;
/** A limit as it is set: 7°. */
export const limitOf = (value: number | null): string => (value === null ? NONE : `${fixed(value, Number.isInteger(value) ? 0 : 1)}°`);
const within = ({ min, max }: CheckReading) => ({ min: limitOf(min), max: limitOf(max) });

// ------------------------------------------------------------------ how it has grown

/** One measured stretch: of a session before, or of this one. */
export interface Point {
  day: string;
  km: number | null;
  unit: string;
  value: number;
  isNow: boolean;
}
/** So many stand side by side: this session's, and the last ones before it. */
const POINTS = 4;

/** The stretch this car's sessions hold, the newest first as they come, turned to go from left to right. */
export function pointsOf(sessions: readonly Sess[]): Point[] {
  const all = sessions.flatMap(({ timingChain, date, km, kmUnit, current }): Point[] =>
    timingChain?.stretch == null ? [] : [{ day: current ? T("Сьогодні") : unbroken(day(date)), km, unit: kmUnit, value: timingChain.stretch, isNow: current }],
  );
  return all.slice(0, POINTS).reverse();
}
/** The last one before this session. */
const before = (points: readonly Point[]): Point | undefined => points.filter(({ isNow }) => !isNow).at(-1);
export const kilometres = ({ km, unit }: Point): string | null => (km === null ? null : unbroken(`${whole(km)} ${unitText(unit)}`));

/** «+0,4° за 9 500 км»: what has come to it since. */
function grownOf(points: readonly Point[]): string | null {
  const [last, now] = [before(points), points.find(({ isNow }) => isNow)];
  if (last === undefined || now === undefined) return null;
  const by = Number((now.value - last.value).toFixed(1));
  const grown = by === 0 ? T("без змін") : `${by > 0 ? "+" : ""}${degrees(by)}`;
  const gone = now.km !== null && last.km !== null && now.unit === last.unit ? now.km - last.km : 0;
  return gone > 0 ? T("{n} за {km}", { n: grown, km: unbroken(`${whole(gone)} ${unitText(now.unit)}`) }) : grown;
}

// ------------------------------------------------------------------ the numbers of this moment

export function tilesOf(seen: TimingChainSnapshot | null, state: SessionState, view: View, points: readonly Point[]): Tile[] {
  const [revs, coolant] = [seen?.moment.revs.value ?? null, seen?.moment.coolant ?? null];
  const unknown = seen === null || seen.state === "RUNNING" ? T("зчитую…") : seen.verdict === "NO_ANSWER" ? T("не відповідає") : T("не зчитано");
  const last = before(points);
  const [stands, isCold] = [seen?.hint === "START_THE_ENGINE", seen?.hint === "WARM_UP"];
  return [
    {
      title: T("Оберти"),
      figure: figureOf(revs, "rpm"),
      words: revs === null ? unknown : revs > 0 ? T("двигун працює") : T("двигун стоїть"),
      mark: stands ? "BAD" : null,
      isNow: stands,
    },
    {
      title: T("Двигун"),
      figure: figureOf(coolant?.value ?? null, "degC"),
      words: coolant?.min == null ? unknown : T("треба від {value}", { value: figureOf(coolant.min, "degC") }),
      mark: markOf(coolant?.fits ?? null, isCold),
      isNow: isCold,
    },
    mileageTile(goneOf(view, state.mileage)),
    { title: T("Минулого разу"), figure: last === undefined ? NONE : degrees(last.value), words: last?.day ?? T("ще не міряли") },
  ];
}

// ------------------------------------------------------------------ the codes that go with it

/** The camshaft stands against the crankshaft not as it should: what a stretched chain sets, and not it alone. */
const SHAFTS = /^P001[67]/;
/** Every other code of the camshafts' places and of what turns them. */
const PHASES = /^P00(?:0[89]|[12]\d)/;
const ofEngine = (state: SessionState, { block }: Fault): boolean => block === engineBlockOf(state)?.ecuFamily;
/** A code this check goes with: the key to it stands beside its words. */
export const isOfChain = (state: SessionState, fault: Fault): boolean => ofEngine(state, fault) && SHAFTS.test(fault.code);

export function factsOf(seen: TimingChainSnapshot | null, state: SessionState, view: View): Fact[] {
  const engine = view.blocks.find(({ id }) => id === engineBlockOf(state)?.ecuFamily);
  const its = view.faults.filter((fault) => ofEngine(state, fault));
  const shafts = its.find(({ code }) => SHAFTS.test(code));
  const phase = its.find(({ code }) => PHASES.test(code));
  const program: Fact =
    seen?.isKnown == null
      ? { mark: "WAITING", words: T("Програму двигуна ще не названо"), note: T("її називає блок двигуна") }
      : seen.isKnown
        ? { mark: "GOOD", words: T("Програму двигуна розпізнано"), note: T("відомо, де в ній ці числа") }
        : { mark: "WARN", words: T("Програми двигуна немає в даних"), note: seen.software };
  const codes: Fact =
    shafts !== undefined
      ? { mark: "BAD", words: T("Є код {code}", { code: shafts.code.slice(0, 5) }), note: T("положення валів не збігаються") }
      : phase !== undefined
        ? { mark: "WARN", words: T("Є код {code}", { code: phase.code.slice(0, 5) }), note: small(phase.text) }
        : engine === undefined || engine.state === "mute"
          ? { mark: "WAITING", words: T("Кодів двигуна не прочитано"), note: T("блок їх не дав") }
          : { mark: "GOOD", words: T("Кодів про фази ГРМ немає"), note: T("у блоці двигуна") };
  return [program, codes];
}

// ------------------------------------------------------------------ what to do now, and what came of it

const KEEP_IT_RUNNING = () => ({ mark: "NEXT" as const, title: T("Двигун нехай працює"), text: T("авто стоїть на місці") });

/** Until the numbers are read: what the check waits for, one thing at a time. */
function waitingOf({ hint, moment: { revs, coolant } }: TimingChainSnapshot): Partial<Order> {
  const from = figureOf(coolant.min, "degC");
  const rest: Todo[] = [
    { title: T("Далі DX зробить сам"), text: T("Число правильне лише на прогрітому двигуні. Щойно стане {n}, DX його зчитає.", { n: from }), steps: [], page: null },
  ];
  if (hint === "START_THE_ENGINE") {
    return {
      big: T("Заведіть двигун"),
      text: T("Розтягнення видно, лише коли двигун працює й прогрітий."),
      now: KEEP_IT_RUNNING(),
      todo: rest,
    };
  }
  if (hint === "WARM_UP") {
    const now = figureOf(coolant.value, "degC");
    return { big: T("Прогрійте двигун"), text: T("Зараз {now}, а треба від {n}.", { now, n: from }), now: KEEP_IT_RUNNING(), todo: rest };
  }
  if (revs.value === null || coolant.value === null) return { text: T("Питаю двигун, яка в нього програма і чи він прогрітий.") };
  return { big: T("Ще кілька секунд"), text: T("Двигун прогрітий. DX дасть йому попрацювати десять секунд і зчитає числа."), now: KEEP_IT_RUNNING() };
}

const REPLACED_LATELY = () => T("Міняли нещодавно? Покажіть звіт тому, хто це робив.");
const whatToDo = (steps: string[]): Todo => ({ title: T("Що робити"), text: null, steps, hasReport: true, page: null });

/** What the two angles say. */
function foundOf({ finding, stretch, shift, software }: TimingChainSnapshot, points: readonly Point[]): Partial<Order> {
  const n = stretch.value === null ? NONE : degrees(stretch.value);
  if (finding === "GOOD") {
    const grown = grownOf(points);
    return {
      big: T("Ланцюг у нормі"),
      text:
        (stretch.value ?? 0) > 0
          ? T("Розтягнувся на {n}, а дозволено до {max}. Міняти його не треба.", { n, ...within(stretch) })
          : T("Ланцюг не розтягнувся: {n}, а норма від {min} до {max}. Міняти його не треба.", { n, ...within(stretch) }),
      facts: grown === null ? [] : [[T("З минулого разу"), grown]],
      todo: [
        {
          title: T("Коли перевірити знову"),
          text: T("Під час наступної заміни оливи: так буде видно, чи він розтягується далі."),
          steps: [],
          hasReport: true,
          page: null,
        },
      ],
    };
  }
  if (finding === "STRETCHED") {
    return {
      big: T("Ланцюг розтягнувся"),
      text: T("На {n}, а дозволено до {max}. Поршні клапанів поки не дістають.", { n, ...within(stretch) }),
      todo: [whatToDo([T("Ще не міняли? Час замінити ланцюг ГРМ у зборі."), REPLACED_LATELY()])],
    };
  }
  if (finding === "VALVES") {
    return {
      big: T("Заглушіть двигун"),
      text: T("Розподільний вал зсунувся на {n}, а норма від {min} до {max}. Поршень може дістати клапан.", {
        n: shift.value === null ? NONE : degrees(shift.value),
        ...within(shift),
      }),
      todo: [whatToDo([T("Не заводьте його, доки ланцюг не перевірять."), T("Ще не міняли? Замініть ланцюг ГРМ у зборі."), REPLACED_LATELY()])],
    };
  }
  if (finding === "SET_WRONG") {
    return {
      big: T("Вал стоїть не так, як має"),
      text: T("Розтягнення {n}, а норма від {min} до {max}.", { n, ...within(stretch) }),
      todo: [whatToDo([T("Ще не міняли? Замініть ланцюг ГРМ у зборі."), REPLACED_LATELY()])],
    };
  }
  if (finding === "NOT_BELIEVABLE") {
    return {
      big: T("Числам вірити не можна"),
      text: T("Двигун відповів, але стояти так його вали не можуть."),
      todo: [whatToDo([T("Натисніть «Повторити»."), T("Вийде те саме? Покажіть звіт майстрові.")])],
    };
  }
  if (finding === "UNKNOWN_SOFTWARE") {
    return {
      big: T("Програми двигуна немає в даних"),
      text: T("Двигун називає її {name}. Де в ній лежать ці числа, невідомо, а вгадувати DX не буде.", { name: software ?? NONE }),
      todo: [
        {
          title: T("Що можна зробити"),
          text: T("Дізнайтеся, чи є для цього двигуна новіша програма: можливо, її DX уже знає."),
          steps: [],
          page: null,
        },
      ],
    };
  }
  return {
    big: T("Двигун не дав цих чисел"),
    text: T("Блок двигуна відповідає, але розтягнення ланцюга не показує."),
    todo: [{ title: null, text: null, steps: [], page: "faults" }],
  };
}

export function orderOf(check: SessionState["chain"], points: readonly Point[], isKept: boolean): Order {
  const result = (more: Partial<Order>): Order => ({ ...NOTHING, head: T("Підсумок"), ...more });
  const again = T("Перевірте кабель і запалювання, тоді повторіть.");
  if (check === null) return result({ text: T("Зчитую…") });
  if (check === "failed" || check.error !== null || (check.verdict === null && check.state !== "RUNNING")) {
    return result({ big: T("Перевірка не почалася"), text: again });
  }
  if (check.state === "RUNNING") return result(waitingOf(check));
  if (check.finding === null) {
    return check.verdict === "NO_ANSWER"
      ? result({ big: T("Авто не відповідає"), text: again })
      : result({ big: T("Перевірку зупинено"), text: T("Натисніть «Повторити», щоб почати її знову.") });
  }
  return result({ ...foundOf(check, points), foot: isKept && check.stretch.value !== null ? T("Підсумок збережено в історії сесій.") : null });
}

// ------------------------------------------------------------------ what the history and the papers say of it

/** How the check ended, in a line. */
export function endOfChain(kept: KeptTimingChain | null): string | null {
  if (kept === null || kept.stretch === null) return null;
  const n = degrees(kept.stretch);
  if (kept.finding === "GOOD") return T("у нормі, розтягнення {n}", { n });
  if (kept.finding === "STRETCHED") return T("ланцюг розтягнувся на {n}", { n });
  if (kept.finding === "VALVES") return T("поршень може дістати клапан: вал зсунувся на {n}", { n: kept.shift === null ? NONE : degrees(kept.shift) });
  if (kept.finding === "SET_WRONG") return T("вал стоїть не так, як має: розтягнення {n}", { n });
  return null;
}

/** Both angles, for the one who judges by the report. */
export function figuresOfChain(kept: KeptTimingChain | null): Figures {
  const { stretch = null, shift = null } = kept ?? {};
  if (endOfChain(kept) === null || stretch === null) return { head: [], lines: [] };
  return {
    head: [T("Що виміряно"), T("Число")],
    lines: [[T("Розтягнення ланцюга"), degrees(stretch)], ...(shift === null ? [] : [[T("Зсув розподільного вала"), degrees(shift)]])],
  };
}
