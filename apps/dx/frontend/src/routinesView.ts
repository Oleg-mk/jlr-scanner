import type {
  AcceptedOperationSummary,
  ConfiguredRoutines,
  ModuleSurveyEntry,
  RoutineOccasion,
  RoutineRunPlan,
  RoutineRunSnapshot,
  RoutineStep,
  RoutineWithheld,
  SelfTestSummary,
} from "./contracts.generated";
import type { Procedure } from "./proceduresView";
import { T, W } from "./words";

/**
 * «Тести та сервіс» (the prototype's, the owner's «так роби» of 2026-12-08): the self tests and the
 * resets of ProwlOne's reviewed table that the blocks which answered offer (ADR-0036, step 2), each run
 * as SDD's own data runs it on this car - what the core runs, and nothing beside it. A procedure of one
 * engine waits while the car's engine is not stated. Free runs the self tests and the counters; the
 * learned values and the records are Pro.
 */
export type ProcKind = "S" | "L" | "C" | "R";

export interface Proc {
  key: string;
  block: string;
  kind: ProcKind;
  /** Our words for SDD's name, where we have them. */
  name: string;
  /** SDD's own name. */
  english: string;
  /** The routine's number in the block's document. */
  number: string;
  /** The self test's identifier in its pack; empty for a reset. */
  testId: string;
  /** The reset's identifier; none for the self test. */
  routine: string | null;
  seconds: number | null;
  pro: boolean;
  /** One engine's procedure, while the car's engine is not stated. */
  held: boolean;
  /** Why the core does not run it here; none where it does. */
  withheld: RoutineWithheld | null;
  plan: RoutineRunPlan | null;
}

/** What each kind does, in the owner's words (the prototype's, over ProwlOne's sentences, «блок» for «модуль»). */
export const KIND: Record<ProcKind, { group: string; what: string; done: string | null }> = {
  S: { group: W("Самотест блоку"), what: W("Блок зараз перевірить себе і запише коди того, що знайде."), done: null },
  L: {
    group: W("Скидання навчених значень"),
    what: W("Блок забуде вивчене і вивчить знову під час їзди; до того він може поводитись інакше."),
    done: W("Навчені значення скинуто. Блок вивчить їх знову під час їзди."),
  },
  C: { group: W("Скидання лічильників"), what: W("Лічильник почне спочатку, як після обслуговування, яке він рахує."), done: W("Лічильник скинуто.") },
  R: { group: W("Стирання записів"), what: W("Запис буде стерто, прочитати його знову не вдасться."), done: W("Запис стерто.") },
};

/** Our names for those SDD writes in the reviewed table (the owner's «Приймаю», 2026-12-08). */
const NAMES: Record<string, string> = {
  "adaption data clear": W("Скидання даних адаптації"),
  "clear self-learning data": W("Скидання самонавчених даних"),
  "clear pre-adaptations": W("Скидання попередніх адаптацій"),
  "reset all adaptions": W("Скидання всіх адаптацій"),
  "clear adaption values": W("Скидання значень адаптації"),
  "adaption clear": W("Скидання адаптації"),
  "clear adaptations": W("Скидання адаптацій"),
  "clear adaptation": W("Скидання адаптації"),
  "air conditioning system adaption clear": W("Скидання адаптації кондиціонера"),
  "reset ac compressor protection counter": W("Скидання лічильника захисту компресора кондиціонера"),
  "high pressure fuel system adaption clear": W("Скидання адаптації паливної системи високого тиску"),
  "oil change reset": W("Скидання після заміни оливи"),
  "service interval reset": W("Скидання сервісного інтервалу"),
  "reset dpf pressure sensor adaptation value": W("Скидання адаптації датчика тиску сажового фільтра"),
  "reset fuel mass observer": W("Скидання розрахунку маси палива"),
  "reset injector pilot correction learning": W("Скидання навчання корекції пілотного впорскування"),
  "reset of battery monitoring data": W("Скидання даних контролю батареї"),
  "ignition counter reset": W("Скидання лічильника вмикань запалювання"),
  "reset disc wear protection": W("Скидання контролю зношення гальмівних дисків"),
  "reset oil market counter": W("Скидання лічильника оливи за ринком"),
  "reset water in fuel level": W("Скидання рівня води в паливі"),
  "clear oil degradation": W("Скидання оцінки старіння оливи"),
  "clear flight recorder data": W("Стирання записів бортового реєстратора"),
  "erase flight recorder data": W("Стирання записів бортового реєстратора"),
  "erase data record": W("Стирання записаних даних"),
  "clear particulate values": W("Стирання значень сажового фільтра"),
};
const SELF_TEST = W("Самотест блоку");
const KIND_OF: Record<string, ProcKind> = { LEARNED_VALUES: "L", COUNTER: "C", RECORD: "R" };

/**
 * The procedures the blocks declare of the reviewed table: those the core runs, those it would run once the
 * engine is stated, and those it does not run here, with the reason - the page lists the first two, and says
 * the reason of the third where a person looks for it.
 */
export function procsOf(entries: readonly ModuleSurveyEntry[], configured: ConfiguredRoutines | null | undefined): Proc[] {
  const out: Proc[] = [];
  for (const entry of entries) {
    const settled = configured?.modules.find((one) => one.ecuFamily === entry.ecuFamily);
    const tests: SelfTestSummary[] = settled?.selfTests ?? entry.selfTests;
    const operations: AcceptedOperationSummary[] = settled?.acceptedOperations ?? entry.acceptedOperations ?? [];
    for (const test of tests) {
      const held = test.run === null || test.run === undefined;
      if (held && test.withheld !== "ENGINE_NOT_STATED") continue;
      const withheld = held ? (test.withheld ?? null) : null;
      const time = test.run?.timeMs ?? test.timeMs ?? null;
      out.push({
        key: `${entry.ecuFamily}|test|${test.testId}`,
        block: entry.ecuFamily,
        kind: "S",
        name: SELF_TEST,
        english: test.name,
        number: "0202",
        testId: test.testId,
        routine: null,
        seconds: time === null ? null : Math.round(time / 1000),
        pro: false,
        held,
        withheld,
        plan: test.run ?? null,
      });
    }
    for (const operation of operations) {
      const line = operation.runnable ?? operation.lineKind;
      const kind = operation.kind === "ROUTINE" && line ? KIND_OF[line] : undefined;
      if (kind === undefined) continue;
      const runs = operation.run !== null && operation.run !== undefined;
      const withheld = runs ? null : (operation.withheld ?? null);
      if (!runs && withheld === null) continue;
      const held = withheld === "ENGINE_NOT_STATED";
      const english = operation.name ?? operation.identifier;
      out.push({
        key: `${entry.ecuFamily}|${operation.identifier}`,
        block: entry.ecuFamily,
        kind,
        name: NAMES[english.toLowerCase()] ?? english,
        english,
        number: operation.identifier.replace(/^0x/i, "").toUpperCase().padStart(4, "0"),
        testId: "",
        routine: operation.identifier,
        seconds: null,
        pro: kind === "L" || kind === "R",
        held,
        withheld,
        plan: operation.run ?? null,
      });
    }
  }
  return out;
}

/** A procedure's name as the page writes it: ours, and its number where two of a block's are alike (the owner, 2026-12-09). */
export function procName(proc: Proc, all: readonly Proc[]): string {
  const alike = all.filter((one) => one.block === proc.block && one.name === proc.name).length > 1;
  return `${T(proc.name)}${alike ? ` · ${T("номер {n}", { n: proc.number })}` : ""}`;
}

/**
 * After the car's own maintenance (the owner, 2026-12-21: «підтримую твоє бачення»): what a person
 * looks for in his words, each the procedure SDD has for that car - by what SDD says it is for.
 */
export const AFTER_SERVICE: ReadonlyArray<{
  id: string;
  words: string;
  fits: (proc: Proc) => boolean;
  /** The same work as SDD does it whole (ADR-0051): shown step by step where the block's own reset is not run or not there. */
  whole: (one: Procedure) => boolean;
}> = [
  {
    id: "battery",
    words: W("Після заміни акумулятора"),
    fits: (proc) => proc.plan?.occasions?.includes("BATTERY_REPLACED") === true || /battery monitoring/i.test(proc.english),
    whole: (one) => /^battery replacement$/i.test(one.english),
  },
  {
    id: "oil",
    words: W("Після заміни оливи"),
    fits: (proc) => proc.plan?.occasions?.includes("OIL_CHANGED") === true || /^oil change reset$/i.test(proc.english),
    // The transfer case has an oil change of the same name.
    whole: (one) => /^oil (change|service counter) reset$/i.test(one.english) && one.blocks.includes("PCM"),
  },
  {
    id: "service",
    words: W("Сервісний інтервал"),
    fits: (proc) => /service interval/i.test(proc.english),
    whole: (one) => /^service interval reset$/i.test(one.english),
  },
];

/** Whether the page lists it among the procedures: what runs, and what waits for the engine. */
export const listed = (proc: Proc): boolean => proc.withheld === null || proc.withheld === "ENGINE_NOT_STATED";

/** Why a procedure is not run here, in words; the engine's own case has its note and its field. */
export function withheldSentence(reason: RoutineWithheld): string {
  switch (reason) {
    case "PROTECTED_ACCESS":
      return T("Цю процедуру блок виконує лише після відкриття захищеного доступу, а ProwlOne DX захищеного доступу не відкриває.");
    case "NO_PROCEDURE":
      return T("Блок має цю процедуру, але в даних немає, як її виконати.");
    case "SEVERAL_WAYS":
      return T("Цю процедуру виконують кількома способами, і з опису авто не видно, який потрібен.");
    case "ENGINE_NOT_STATED":
      return T("Блок оголошує цю процедуру лише для одного двигуна, а двигун цього авто не визначено, тому її не запускаємо.");
    case "LIBRARY_OLDER":
      return T("Ваша копія даних старіша і не каже, як виконати цю процедуру.");
    case "NOT_OFFERED":
      return T("Для цього авто цієї процедури не передбачено.");
    case "PART_OF_PROCEDURE":
      return T("На цьому авто це лише крок більшої процедури, якої ProwlOne DX поки не виконує.");
    case "CONFIGURATION_NOT_READ":
      return T("Чи потрібна ця процедура цьому авто, видно з конфігурації, а її не прочитано.");
  }
}

/** When SDD says a reset is needed. */
export function occasionSentence(occasion: RoutineOccasion): string {
  switch (occasion) {
    case "OIL_CHANGED":
      return T("Після заміни оливи двигуна.");
    case "GEARBOX_OIL_CHANGED":
      return T("Після заміни оливи в коробці передач або коли коробку замінено, а її блок керування залишено.");
    case "PARTICULATE_FILTER_REPLACED":
      return T("Лише після заміни сажового фільтра: якщо скинути без нового, старий фільтр може переповнитися й пошкодитися.");
    case "FILTER_PRESSURE_SENSOR_REPLACED":
      return T("Після заміни датчика перепаду тиску сажового фільтра.");
    case "INJECTION_PARTS_REPLACED":
      return T("Після заміни витратоміра повітря або іншої деталі впорскування пального.");
    case "WATER_DRAINED":
      return T("Після того, як воду злито з паливної системи вручну.");
    case "SHORT_CIRCUIT_MENDED":
      return T("Після того, як коротке замикання, на яке вказує код цього блоку, знайдено й усунуто: поки замикання є, процедура не завершиться.");
    case "HEADLAMP_WARNING_LIT":
      return T("Коли горить лампа несправності адаптивних фар.");
    case "BRAKE_DISCS_REPLACED":
      return T("Лише після заміни всіх гальмівних дисків.");
    case "BATTERY_REPLACED":
      return T("Лише після встановлення нового акумулятора.");
    case "REFRIGERANT_CIRCUIT_OPENED":
      return T("Після того, як холодильний контур кондиціонера розгерметизовували.");
    case "AIR_CONDITIONING_SERVICED":
      return T("Після заміни вузла кондиціонера або заправлення системи, коли всі інші несправності усунуто.");
    case "HIGH_PRESSURE_PUMP_REPLACED":
      return T("Після заміни паливного насоса високого тиску, коли всі інші несправності усунуто.");
  }
}

/**
 * SDD's steps around a reset as things to do, one sentence each (ProwlOne's). A block answers only
 * with the ignition on, and SDD's clearing of the codes switches it on again where the step before put
 * it off; a selector put in Park before the reset is left there.
 */
export function stepSentences(steps: readonly RoutineStep[], parked = false): string[] {
  let off = false;
  return steps.map((step) => {
    const again = off;
    if (step !== "WAIT_TEN_SECONDS") off = step === "IGNITION_OFF";
    switch (step) {
      case "IGNITION_ON":
        return again ? T("Знову увімкніть запалювання.") : T("Увімкніть запалювання, двигун не заводьте.");
      case "IGNITION_OFF":
        return T("Вимкніть запалювання.");
      case "GEAR_PARK":
        return parked ? T("Селектор коробки лишіть у положенні P.") : T("Селектор коробки в положенні P.");
      case "WAIT_TEN_SECONDS":
        return T("Зачекайте 10 секунд.");
      case "CLEAR_CODES":
        return again ? T("Знову увімкніть запалювання і зітріть коди несправностей цього блоку.") : T("Зітріть коди несправностей цього блоку.");
      case "READ_CODES":
        return again
          ? T("Знову увімкніть запалювання і прочитайте коди цього блоку: той, що повернувся, присутній.")
          : T("Прочитайте коди цього блоку: той, що повернувся, присутній.");
    }
  });
}

/** What a run came to, in a sentence. */
export function outcomeOf(proc: Pick<Proc, "kind">, run: RoutineRunSnapshot): { done: boolean; text: string } {
  if (run.state === "COMPLETED") {
    if (run.verdict === "FAILED") return { done: false, text: T("Блок повідомив, що процедура не вдалася.") };
    if (run.verdict === "ABORTED") return { done: false, text: T("Блок перервав процедуру.") };
    if (proc.kind === "S") {
      // Not read again, or not read before: what the test logged is not known, and nothing is called new (2026-12-22).
      if (run.codesAfter === null) return { done: true, text: T("Тест виконано, але прочитати коди знову не вдалося: що записав тест, невідомо.") };
      if (run.codesBefore === null)
        return {
          done: true,
          text: T("Тест виконано; блок тримає кодів: {n}. Які з них нові, невідомо: до тесту його коди не читали.", { n: run.codesAfter.length }),
        };
      const found = run.codesFound.length;
      const held = run.codesAfter.length;
      return {
        done: true,
        text: found
          ? T("Тест записав нові коди: {n}.", { n: found })
          : T("Тест не записав нових кодів; блок тримає кодів: {n}.", { n: held }),
      };
    }
    return { done: true, text: T(KIND[proc.kind].done ?? "") };
  }
  // One still running here is one the window lost with the cable (2026-12-25).
  if (run.state === "UNKNOWN" || run.state === "RUNNING")
    return { done: false, text: T("Невідомо, чи процедура виконалась: блок не відповів на запуск, або кабель тим часом виймали з авто.") };
  if (run.state === "REFUSED") return { done: false, text: T("Блок відмовився виконати процедуру. Перевірте кроки перед запуском і спробуйте ще раз.") };
  if (run.state === "STOPPED") return { done: false, text: T("Процедуру зупинено.") };
  if (run.state === "TIMED_OUT") return { done: false, text: T("Блок не дав результату вчасно.") };
  return { done: false, text: T("Запустити процедуру не вдалося. Перевірте, чи ввімкнено запалювання, і спробуйте ще раз.") };
}
