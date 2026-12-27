import { enginesOf } from "./engines";
import type { PageId } from "./pages";
import type { Named, SessionState } from "./session";

/**
 * What a person does, in order, before a page has anything to show (2026-12-27, the owner: «простий користувач … одразу
 * тисне поточні дані і отримує пустий екран, нема підказок»; «без вибору двигуна ми не повинні давати йти далі … любий
 * клік - вспливає підказка, що потрібно зробити»). A page that waits is closed: the menu has a lock beside it, and a press
 * on it leads nowhere and says these steps.
 */
export type StepId = "data" | "cable" | "ignition" | "engine" | "check";
export interface Step {
  id: StepId;
  state: "done" | "now" | "later";
}

/** Nothing; the car, whose blocks are shown as they answer; the whole check. */
const NEEDS: Record<PageId, "nothing" | "car" | "check"> = {
  overview: "nothing",
  faults: "car",
  cause: "check",
  network: "car",
  live: "check",
  tests: "check",
  configuration: "check",
  sessions: "check",
  mileage: "check",
  battery: "check",
};

/**
 * The year had several engines, and neither the car's number nor the person has said which of them this is: it is chosen
 * before anything is read. Without it the engine's own block may be left out, and what is shown looks whole and is not. A
 * number that says no more than the kind, "a six-cylinder diesel" where there were two, does not settle it.
 */
export const isEngineAwaited = ({ engine, car }: Named): boolean => engine === null && enginesOf(car).length > 1;

/** The steps to a page, each as it stands; null where the page has what it shows. */
export function stepsTo(page: PageId, state: SessionState): Step[] | null {
  const need = NEEDS[page];
  const { stage, named, model, part, survey } = state;
  const met = named !== null && stage >= 2;
  const engine = met && !isEngineAwaited(named);
  // Its blocks are known a moment after its engine is, and only then has a page of them what to show.
  if (need === "nothing" || (engine && survey !== null && (need === "car" || stage === 3))) return null;
  const done: Record<StepId, boolean> = {
    data: state.data.state === "ready" && part === null,
    cable: state.connected && (model !== null ? stage >= 1 : state.supply !== "none"),
    // The car has said who it is, though its part of the data may still be on its way.
    ignition: met || part !== null,
    engine,
    check: false,
  };
  const ids: StepId[] = [
    // Said only while it is to be done: it is done once for a month and more.
    ...(done.data ? [] : (["data"] as const)),
    "cable",
    "ignition",
    "engine",
    // A page of its blocks waits for their list alone, once the engine is known; and that wait is said too.
    ...(need === "check" || engine ? (["check"] as const) : []),
  ];
  const now = ids.find((id) => !done[id]);
  return ids.map((id) => ({ id, state: done[id] ? "done" : id === now ? "now" : "later" }));
}
