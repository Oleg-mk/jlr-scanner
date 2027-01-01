import type { CylinderReading, HeldFaultCode, KeptMisfire, MisfireSnapshot } from "./contracts.generated";
import { isWhole } from "./course";
import { engineBlockOf, listed } from "./sayings";
import type { SessionState } from "./session";
import { figureOf, howOften, NONE, NOTHING, type Order, type Tile, type Todo } from "./trialView";
import type { Fault, View } from "./view";
import { T, whole } from "./words";

/**
 * SDD's check for misfires by cylinder (ADR-0056), told as the drawing the owner approved tells it («Так, будуй»,
 * 2026-12-28): which cylinder it is, how often, and what may be behind it. The core reads the engine's own counts and says
 * which of them are too many; here is how that is said.
 */

export function tilesOf(seen: MisfireSnapshot | null): Tile[] {
  const { engineSpeed, coolant, roadSpeed, load } = seen ?? { engineSpeed: null, coolant: null, roadSpeed: null, load: null };
  const unknown = seen === null || seen.state === "RUNNING" ? T("зчитую…") : seen.verdict === "NO_ANSWER" ? T("не відповідає") : T("не зчитано");
  return [
    {
      title: T("Оберти"),
      words: engineSpeed === null ? unknown : engineSpeed > 0 ? T("двигун працює") : T("двигун стоїть"),
      figure: figureOf(engineSpeed, "rpm"),
    },
    { title: T("Двигун"), words: T("охолодна рідина"), figure: figureOf(coolant, "degC") },
    {
      title: T("Швидкість"),
      words: roadSpeed === null ? unknown : roadSpeed > 0 ? T("авто їде") : T("авто стоїть"),
      figure: figureOf(roadSpeed, "kph"),
    },
    { title: T("Навантаження"), words: T("на двигун"), figure: figureOf(load, "pct") },
  ];
}

/** How often a cylinder has not fired: since the engine was started, large; on average, under it. */
export const countOf = ({ count }: CylinderReading): string => (count === null ? NONE : whole(count));
export const averageOf = ({ mark, average }: CylinderReading): string =>
  mark === "SILENT" ? T("блок не рахує") : T("у середньому {n}", { n: average === null ? NONE : whole(average) });

const isBad = ({ mark }: CylinderReading): boolean => mark === "BAD";
const isTold = ({ count }: CylinderReading): boolean => count !== null;
const most = (of: "count" | "average", among: readonly CylinderReading[]): number => Math.max(0, ...among.map((one) => one[of] ?? 0));

/** How often, as a share of the most any cylinder has of it: the longer the bar, the worse the cylinder. */
const FEW = 20;
export const shareOf = (of: "count" | "average", one: CylinderReading, among: readonly CylinderReading[]): number =>
  ((one[of] ?? 0) / Math.max(FEW, most(of, among))) * 100;

// ------------------------------------------------------------------ the codes of it

/**
 * The codes of misfires, by SDD's own words of each and the same on every car (ADR-0056): of any cylinder or of one by its
 * number, with little fuel, right after the start, with the fuel cut off, and the maker's own for what harms the catalyst or
 * the emissions.
 */
const MISFIRES = /^P(?:03(?:0\d|1[0-46]|63)|131[3-6])/;

/** A code of misfires kept by the engine's block: this page counts what it speaks of. */
export const isMisfire = (state: SessionState, { block, code }: Fault): boolean => block === engineBlockOf(state)?.ecuFamily && MISFIRES.test(code);

/** The codes of misfires the engine's block keeps. */
export const heldOf = (state: SessionState, view: View): string[] => [
  ...new Set(view.faults.filter((one) => isMisfire(state, one)).map((one) => one.code.slice(0, 5))),
];

/** The code that speaks of what misfires, of the one cylinder or of several at once: what may be behind it is asked by it. */
export function codeOf(state: SessionState, view: View): HeldFaultCode | null {
  const { misfire } = state;
  const block = engineBlockOf(state)?.ecuFamily;
  const bad = misfire === null || misfire === "failed" ? [] : misfire.cylinders.filter(isBad);
  if (block === undefined || bad.length === 0) return null;
  const code = `P03${String(bad.length === 1 ? bad[0].number : 0).padStart(2, "0")}`;
  // Of the type the block keeps it with, where it does.
  const kept = view.faults.find((one) => one.block === block && one.code.startsWith(code));
  return { ecuFamily: block, code: kept?.code ?? `${code}-00`, status: kept?.status ?? null };
}

// ------------------------------------------------------------------ what came of it

export interface About {
  held: readonly string[];
  causes: readonly string[];
  /** The check stays in the car's history. */
  isKept: boolean;
}

/** Which cylinders it is, and how often; `isAtRest` where the engine stands, and its counts are of the drive before. */
function badOf(bad: readonly CylinderReading[], all: readonly CylinderReading[], isAtRest: boolean): Pick<Order, "big" | "text"> {
  const numbers = bad.map((one) => String(one.number));
  if (bad.length === 1) {
    const [{ count, average }] = bad;
    const others = most("count", all.filter((one) => one !== bad[0]));
    const big = T("Циліндр {n}", { n: numbers[0] });
    const rest = !isWhole(all) ? "" : others === 0 ? T("В інших пропусків немає.") : T("В інших щонайбільше {n}.", { n: whole(others) });
    if ((average ?? 0) > (count ?? 0)) {
      return { big, text: T("У середньому за десять запусків пропускав {times}, а від останнього запуску {n}.", { times: howOften(average ?? 0), n: whole(count ?? 0) }) };
    }
    const said = isAtRest
      ? T("За останню поїздку пропустив запалювання {times}.", { times: howOften(count ?? 0) })
      : T("Пропускає запалювання: {times} від запуску двигуна.", { times: howOften(count ?? 0) });
    return { big, text: `${said} ${rest}`.trim() };
  }
  const big = bad.length === all.length ? T("Усі циліндри") : T("Циліндри {list}", { list: listed(numbers) });
  const byCount = most("count", bad) >= most("average", bad);
  const top = most(byCount ? "count" : "average", bad);
  const worst = bad.find((one) => one[byCount ? "count" : "average"] === top)?.number ?? bad[0].number;
  const fill = { n: worst, times: howOften(top) };
  if (!byCount) return { big, text: T("Пропускали в минулих поїздках. Найбільше циліндр {n}: у середньому {times} за десять запусків.", fill) };
  return {
    big,
    text: isAtRest
      ? T("Пропускали запалювання за останню поїздку. Найбільше циліндр {n}: {times}.", fill)
      : T("Пропускають запалювання. Найбільше циліндр {n}: {times} від запуску двигуна.", fill),
  };
}

function goodOf(all: readonly CylinderReading[], isAtRest: boolean): Pick<Order, "big" | "text"> {
  const lone = all.filter((one) => (one.count ?? 0) > 0);
  if (isAtRest) {
    const last = lone.length === 0 ? T("Пропусків у ній не було.") : T("Пропуски в ній були лише поодинокі.");
    return { big: T("Заведіть двигун"), text: `${T("Поки двигун стоїть, тут числа останньої поїздки.")} ${last}` };
  }
  if (lone.length === 0) {
    return { big: T("Пропусків немає"), text: T("Жоден циліндр не пропускав ні від запуску двигуна, ні в середньому за десять запусків.") };
  }
  const list = lone.map((one) => T("циліндр {n} — {times}", { n: one.number, times: howOften(one.count ?? 0) })).join(", ");
  return { big: T("Лише поодинокі пропуски"), text: T("Таке буває і в справного двигуна. Від запуску: {list}.", { list }) };
}

/** What the page's quarter says beside the engine. */
export function orderOf(check: SessionState["misfire"], { held, causes, isKept }: About): Order {
  const result = (more: Partial<Order>): Order => ({ ...NOTHING, head: T("Підсумок"), ...more });
  const reading = result({ text: T("Зчитую лічильники кожного циліндра.") });
  // It hears the check and does not tell for now: with the ignition not fully on, most often. It is asked on all the while.
  const later = (isOn: boolean): Order =>
    isOn
      ? result({ big: T("Лічильників поки немає"), text: T("Блок двигуна відповідає, але лічильників ще не віддає. DX питає далі.") })
      : result({
          big: T("Заведіть двигун"),
          text: T(
            "Блок двигуна відповідає, але лічильників поки не віддає: так буває, коли запалювання увімкнене не повністю. Щойно двигун запрацює, числа з’являться самі.",
          ),
        });
  const again = T("Перевірте кабель і запалювання, тоді повторіть.");
  if (check === null) return reading;
  if (check === "failed" || check.error !== null || (check.verdict === null && check.state !== "RUNNING")) {
    return result({ big: T("Перевірка не почалася"), text: again });
  }
  if (check.verdict === "NOT_COUNTED") {
    return result({
      big: T("Лічильників немає"),
      text: T("Блок двигуна не каже, скільки разів пропускав кожен циліндр. Перегляньте коди несправностей."),
      todo: [{ title: null, text: null, steps: [], page: "faults" }],
    });
  }
  const told = check.cylinders.filter(isTold);
  const bad = told.filter(isBad);
  const isRunning = check.state === "RUNNING";
  if (told.length === 0 || (!isWhole(check.cylinders) && (isRunning || bad.length === 0))) {
    if (isRunning) return check.refusesForNow ? later((check.engineSpeed ?? 0) > 0) : reading;
    // An engine that was to say itself which cylinders it counts may have no such counts at all.
    if (check.verdict === "NO_ANSWER" && check.cylinders.length === 0) {
      return result({
        big: T("Двигун не відповів"),
        text: `${again} ${T("Якщо з ними все гаразд, цей двигун не показує пропусків за циліндрами.")}`,
        todo: [{ title: null, text: null, steps: [], page: "faults" }],
      });
    }
    if (check.verdict === "NO_ANSWER") return result({ big: T("Авто не відповідає"), text: again });
    return result({ big: T("Перевірку зупинено"), text: T("Натисніть «Повторити», щоб почати її знову.") });
  }

  const isAtRest = check.engineSpeed === 0;
  const grown = (bad.length > 0 ? bad : told).reduce((sum, one) => sum + one.grown, 0);
  const silent = check.cylinders.filter((one) => one.mark === "SILENT").map((one) => String(one.number));
  const todo: Todo[] = [];
  if (bad.length > 0 && isAtRest) {
    todo.push({ title: T("Заведіть двигун"), text: T("Так буде видно, чи є пропуски й зараз."), steps: [], page: null });
  }
  if (bad.length > 0 && causes.length > 0) todo.push({ title: T("Можливі причини"), text: null, steps: [], causes, page: null });
  if (bad.length === 0 && !isAtRest) {
    todo.push({ title: T("Троїть лише на ходу?"), text: T("Проїдьте вдвох: ноутбук тримає пасажир. Сторінка рахує й на ходу."), steps: [], page: null });
  }
  if (held.length > 0) {
    const text = held.length === 1 ? T("Блок двигуна записав код {code}.", { code: held[0] }) : T("Блок двигуна записав коди {list}.", { list: listed(held) });
    todo.push({ title: null, text, steps: [], page: "faults" });
  }
  const foot = [
    check.verdict === "NO_ANSWER" ? T("Авто перестало відповідати: це останні числа.") : "",
    isWhole(check.cylinders) ? "" : T("Зчитано не всі циліндри."),
    silent.length === 0
      ? ""
      : silent.length === 1
        ? T("Про циліндр {list} блок двигуна не каже.", { list: silent[0] })
        : T("Про циліндри {list} блок двигуна не каже.", { list: listed(silent) }),
    check.watchComplete === false ? T("Блок двигуна ще не закінчив власної перевірки запалювання, тож пропусків може бути більше.") : "",
    !isRunning && isKept ? T("Підсумок збережено в історії сесій.") : "",
  ];
  return result({
    ...(bad.length > 0 ? badOf(bad, check.cylinders, isAtRest) : goodOf(told, isAtRest)),
    facts: [[T("За час перевірки"), grown > 0 ? `+${whole(grown)}` : "0"]],
    todo,
    foot: foot.filter((one) => one !== "").join(" ") || null,
  });
}

// ------------------------------------------------------------------ what the history and the report say of it

/** Which cylinders misfired, in a line; that none did is said where every one of them was counted, and else nothing. */
export function endOfMisfire(kept: KeptMisfire | null): string | null {
  const all = kept?.cylinders ?? [];
  const bad = all.filter(isBad);
  if (bad.length === 0) return all.length > 0 && all.every(isTold) ? T("немає") : null;
  return bad
    .map(({ number, count, average }) => {
      const fill = { n: number, times: howOften(count ?? 0), average: whole(average ?? 0) };
      return average === null ? T("циліндр {n} — {times}", fill) : T("циліндр {n} — {times}, у середньому {average}", fill);
    })
    .join("; ");
}
