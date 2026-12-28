import { isEngineBlock } from "./model";
import { isAsked, LISTEN_SECONDS, type SessionState } from "./session";
import { ANSWERED, routeName, type Block, type FaultState, type View } from "./view";
import { counts, decimal, T, unit, W } from "./words";

/** Sentences and figures that more than one page says. */

/** 12,9 V as the cable gives it, to a tenth. */
export const voltsText = (millivolts: number | null | undefined): string =>
  millivolts === null || millivolts === undefined ? "—" : `${decimal((Math.round(millivolts / 100) / 10).toFixed(1))} ${unit("V")}`;

/** 150 134 km. */
export const unitText = (of: string): string => (of === "km" ? unit("km") : of);

const STATE_WORD: Record<FaultState, string> = { active: W("Активний"), stored: W("Збережений"), historic: W("Історичний") };
export const faultWord = (state: FaultState): string => T(STATE_WORD[state]);

/** "{n} codes remain": the word that goes with the number. */
export const remain = (count: number): string => counts(count, "лишився", "лишилося", "лишилося");

/** The gateways in front of a line's blocks, by name. */
export const gatewaysOf = (blocks: Block[]): string => [...new Set(blocks.map((block) => block.gateway))].join(", ");

/** What the check is doing now, in a line. */
export function checkWords({ doing }: SessionState, view: View): string {
  if (doing === "listening") return T("Слухаю лінію {line}: {s} с", { line: view.quiet.map(routeName).join(", "), s: LISTEN_SECONDS });
  if (doing === "mileage") return T("Читаю пробіг по блоках");
  if (doing === "battery") return T("Читаю дані акумулятора");
  return doing === "blocks" ? T("Перевіряю блоки: {i} з {n}", { i: view.asked, n: view.known }) : T("Читаю конфігурацію авто");
}

/** The engine's own block, where the car's is asked. */
export const engineBlockOf = (state: SessionState) => state.order.find((block) => isEngineBlock(block) && isAsked(block));

/** Where there are no codes, only what the check has established: what is known of codes is known of the blocks that answered. */
export function noCodes(view: View, state: SessionState): string {
  if (state.stage === 2) return T("Перевірка триває.");
  // A block that refused answered, and gave no codes: it is not among those with none (2026-12-22).
  const refused = view.blocks.filter((block) => block.state === "mute").length;
  const answered = view.blocks.filter((block) => ANSWERED.has(block.state)).length - refused;
  const more = refused ? ` ${T("Відмовили дати коди: {n}.", { n: refused })}` : "";
  if (answered > 0) return noCodesIn(answered, view.blocks.length) + more;
  if (refused > 0) return T("Жоден блок не дав своїх кодів: відмовили {n}.", { n: refused });
  return T(view.blocks.every((block) => block.state === "notread") ? "Блоки поки не читаємо." : "Жоден блок не відповів.");
}

export const noCodesIn = (answered: number, known: number): string =>
  T("У блоках, що відповіли, кодів немає. Відповіли {part}.", {
    part: T("{a} з {n}", { a: answered, n: known }).replace(/ /g, "\u00a0"),
  });

/** «1, 2 і 6». */
export const listed = (names: readonly string[]): string =>
  names.length < 2 ? names.join("") : T("{list} і {last}", { list: names.slice(0, -1).join(", "), last: names[names.length - 1] });
