import type { ProcedureStepSummary, ProcedureWording, ServiceProcedureList, ServiceProcedureSummary } from "./contracts.generated";
import type { View } from "./view";
import { decimal, said, T, type Language, type Wording } from "./words";

/**
 * SDD's service procedures of the car, whole and in words (ADR-0051, the owner's «Так, роби» of
 * 2026-12-26): every step, who does it, and what to do where it did not go well. To be read: DX
 * runs none of them. Their words come with the data; what a step says without words of its own is said here.
 */
export interface Procedure {
  key: string;
  name: string;
  /** SDD's own English, by which the maintenance rows of the first list find theirs. */
  english: string;
  /** Which it is of several the data has under one name: the car's equipment or its year decides, and has not. */
  way: number | null;
  blocks: string[];
  /** How many steps there are on the longest way through: the last step's number. */
  length: number;
  why: string;
  steps: Step[];
  fails: string[];
  /** The procedure itself says which of many reasons it is. */
  manyFails: boolean;
  /** The steps a block does only once it is unlocked. */
  locked: number[];
  /** `GWM|0X040E`: the routines its steps run, for a reset that is one of them. */
  routines: ReadonlySet<string>;
}

export interface Step {
  no: number;
  who: string;
  lines: string[];
  choices: Choice[];
}

export interface Choice {
  label: string;
  steps: Step[];
  /** What comes where the choice has no steps of its own; nothing where none of them has. */
  then: string | null;
}

export interface Procedures {
  /** By the system of the car, in SDD's order. */
  groups: Array<{ name: string; procedures: Procedure[] }>;
  all: Procedure[];
  /** How many more the engine decides, which is not stated. */
  waiting: number;
  /** Some are for equipment the car may not have: its configuration was not read. */
  byConfiguration: boolean;
}

/** The heading of what belongs under no other: it stands last. */
const OTHER = "Other";

/** Nothing where the line before has said it in this language too. */
export const wording = (words: ProcedureWording, tongue: Language): string => (tongue === "uk" ? words.ukr : tongue === "en" ? words.eng : words.rus);

/** Who does what neither a person nor a block does; the word alone is another thing on the configuration's page. */
const PROGRAM: Wording = ["Програма", "Program", "Программа"];

/** «40 с», «2,5 хв»: from two minutes on in minutes, and never less than it is. */
const span = (seconds: number): string =>
  seconds < 120 ? `${seconds} ${T("с")}` : `${decimal(Math.ceil(seconds / 30) / 2)} ${T("хв")}`;

function whoOf({ by, kind, ecuFamily, seconds }: ProcedureStepSummary): string {
  const who =
    by === "YOU" ? T("Ви") : by === "PROGRAM" ? said(PROGRAM) : ecuFamily === null ? T("Блок") : T("Блок {id}", { id: ecuFamily });
  if (seconds === null) return who;
  // What is waited takes that long; what a block does may be over sooner.
  return `${who} · ${kind === "WAIT" ? span(seconds) : T("до {time}", { time: span(seconds) })}`;
}

/** What a step says that has no words of its own in the data. */
function plain({ kind, ecuFamily, volts }: ProcedureStepSummary): string {
  switch (kind) {
    case "IGNITION_ON":
      return T("Увімкніть запалювання, двигун не заводьте.");
    case "IGNITION_OFF":
      return T("Вимкніть запалювання.");
    case "ENGINE_RUN":
      return T("Заведіть двигун, хай працює на холостому ходу.");
    case "ENGINE_OFF":
      return T("Заглушіть двигун.");
    case "GEAR_PARK":
      return T("Увімкніть P.");
    case "VOLTAGE":
      return volts === null ? T("Перевіряє акумулятор.") : T("Перевіряє акумулятор: потрібно щонайменше {volts} В.", { volts: decimal(volts) });
    case "CLEAR_CODES":
      return ecuFamily === null ? T("Стирає коди несправностей.") : T("Стирає коди блока {id}.", { id: ecuFamily });
    case "READ_CODES":
      return ecuFamily === null ? T("Читає коди несправностей.") : T("Читає коди блока {id}.", { id: ecuFamily });
    case "WRITE":
      return T("Записує дані.");
    case "RESTART":
      return T("Перезапускається.");
    case "WAIT":
      return T("Чекає.");
    default:
      return T("Виконує внутрішню процедуру.");
  }
}

function tell(one: ServiceProcedureSummary, tongue: Language): Procedure {
  const locked = new Set<number>();
  const routines = new Set<string>();
  const linesOf = (list: readonly ProcedureWording[]) => list.map((words) => wording(words, tongue)).filter((line) => line !== "");
  /** The steps numbered as they come, those of every choice from the choice on: what follows it goes on from the longest. */
  const stepsOf = (steps: readonly ProcedureStepSummary[], from: number, last: boolean): { steps: Step[]; next: number } => {
    let no = from;
    const out = steps.map((step, at): Step => {
      const here = no;
      no += 1;
      if (step.protected) locked.add(here);
      if (step.routine !== null && step.ecuFamily !== null) routines.add(routineKey(step.ecuFamily, step.routine));
      const lines = linesOf(step.text);
      const ends = last && at === steps.length - 1;
      const bare = step.options.every((option) => option.steps.length === 0);
      const choices = step.options.map((option): Choice => {
        const inside = stepsOf(option.steps, here + 1, ends);
        no = Math.max(no, inside.next);
        return {
          label: option.label !== null ? wording(option.label, tongue) : option.answer === "YES" ? T("Якщо так") : T("Якщо ні"),
          steps: inside.steps,
          then: inside.steps.length > 0 || bare ? null : ends ? T("Процедура на цьому закінчується.") : T("Одразу до наступного кроку."),
        };
      });
      return {
        no: here,
        who: whoOf(step),
        lines: step.kind === "ONE_OF" ? [T("Показує одне з:"), ...lines] : lines.length > 0 ? lines : [plain(step)],
        choices,
      };
    });
    return { steps: out, next: no };
  };
  const { steps, next } = stepsOf(one.steps, 1, true);
  return {
    key: one.id,
    name: wording(one.title, tongue),
    english: one.title.eng,
    way: null,
    blocks: one.ecuFamilies,
    length: next - 1,
    why: linesOf(one.why).join(" "),
    steps,
    fails: linesOf(one.fails),
    manyFails: one.manyFails,
    locked: [...locked].sort((a, b) => a - b),
    routines,
  };
}

const routineKey = (block: string, routine: string): string => `${block}|${routine.toUpperCase()}`;

/** The car's procedures as the page lists them, in the language on the screen. */
export function proceduresOf(list: ServiceProcedureList, tongue: Language): Procedures {
  const all = list.procedures.map((one) => tell(one, tongue));
  const alike = (one: Procedure) => all.filter((other) => other.name === one.name && other.blocks.join() === one.blocks.join());
  for (const one of all) {
    const ways = alike(one);
    if (ways.length > 1) one.way = ways.indexOf(one) + 1;
  }
  const headings = new Map(list.procedures.map((one) => [one.group.eng, wording(one.group, tongue)]));
  const groups = [...headings]
    .sort(([a], [b]) => Number(a === OTHER) - Number(b === OTHER))
    .map(([heading, name]) => ({ name, procedures: all.filter((_, at) => list.procedures[at].group.eng === heading) }));
  return { groups, all, waiting: list.waitingForEngine, byConfiguration: list.byConfiguration };
}

/** The whole procedure one of whose steps is this routine of this block. */
export const wholeOf = (block: string, routine: string | null, all: readonly Procedure[]): Procedure | undefined =>
  routine === null ? undefined : all.find((one) => one.routines.has(routineKey(block, routine)));

/** What the page says under the list: what it may hold beyond this car's, and what it has not. */
export function noticeOf(list: Procedures, view: View): string {
  const beyond = [
    ...(list.waiting > 0 && view.named.engine !== null ? [T("Процедур саме для цього двигуна в даних немає.")] : []),
    ...(list.byConfiguration
      ? [T("Показано й процедури для обладнання, якого на авто може не бути: його конфігурацію не прочитано.")]
      : []),
  ];
  return beyond.join(" ") || T("Перелік процедур визначається автомобілем та його комплектацією.");
}

/** «4», «4, 6–9»: the numbers of steps. */
export function numbers(list: readonly number[]): string {
  const runs: number[][] = [];
  for (const one of list) {
    const run = runs.at(-1);
    if (run !== undefined && run.at(-1) === one - 1) run.push(one);
    else runs.push([one]);
  }
  return runs.flatMap((run) => (run.length > 2 ? [`${run[0]}–${run.at(-1)}`] : run.map(String))).join(", ");
}
