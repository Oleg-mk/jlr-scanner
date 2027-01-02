import { enginesOf } from "./engines";
import { ENGINE_CHECKS, isMade, type Made, type Place } from "./pages";
import type { Named, SessionState } from "./session";

/**
 * What a person does, in order, before a page has anything to show (2026-12-27, the owner: «простий користувач … одразу
 * тисне поточні дані і отримує пустий екран, нема підказок»; «без вибору двигуна ми не повинні давати йти далі … любий
 * клік - вспливає підказка, що потрібно зробити»). A page that waits is closed: the menu has a lock beside it, and a press
 * on it leads nowhere and says these steps.
 */
export type StepId = "data" | "cable" | "ignition" | "engine" | "check" | "gearbox";
export interface Step {
  id: StepId;
  state: "done" | "now" | "later";
}

/** Nothing; the data alone; the car, whose blocks are shown as they answer; the whole check. */
const NEEDS: Record<Place, "nothing" | "data" | "car" | "check"> = {
  overview: "nothing",
  faults: "car",
  cause: "check",
  network: "car",
  live: "check",
  tests: "check",
  configuration: "check",
  sessions: "check",
  own: "check",
  mileage: "check",
  crashes: "check",
  alarm: "check",
  terrain: "check",
  battery: "check",
  stopstart: "check",
  engine: "check",
  misfire: "check",
  fueltrim: "check",
  chain: "check",
  gearbox: "check",
  adblue: "check",
  model: "data",
};

/**
 * The year had several engines, and neither the car's number nor the person has said which of them this is: it is chosen
 * before anything is read. Without it the engine's own block may be left out, and what is shown looks whole and is not. A
 * number that says no more than the kind, "a six-cylinder diesel" where there were two, does not settle it.
 */
export const isEngineAwaited = ({ engine, car }: Named): boolean => engine === null && enginesOf(car).length > 1;

/** Whether this car has the check of that page, and what of it is still to be said where it has. */
export const offerOf = (place: Made, state: SessionState) =>
  ({
    stopstart: state.stopStartOffer,
    misfire: state.misfireOffer,
    fueltrim: state.fuelTrimOffer,
    chain: state.chainOffer,
    gearbox: state.gearboxOffer,
    adblue: state.adblueOffer,
    crashes: state.crashOffer,
    alarm: state.alarmOffer,
    terrain: state.terrainOffer,
  })[place];
/** That check as it was last seen. */
const seenOf = (place: Made, { stopStart, misfire, fuelTrim, chain, gearbox, gears, adblue, crashes, alarm, terrain }: SessionState) =>
  // The gearbox's page has two of them: either is something to show.
  ({ stopstart: stopStart, misfire, fueltrim: fuelTrim, chain, gearbox: gearbox ?? gears, adblue, crashes, alarm, terrain })[place];

/**
 * A page may have nothing for this car, whatever is done: SDD has no such check for it, the data of this computer are older
 * than the check, and then nothing is known of the car (2026-12-27), the block it is made with kept silent, or it has said
 * itself that there is no such thing (2026-12-29).
 */
export type Lack = "car" | "data" | "silent" | "none";
export function lackOf(place: Place, state: SessionState): Lack | null {
  if (place === "engine") {
    // Its page has nothing where none of its checks is for this car; of one the data may be too old to say.
    const lacks = ENGINE_CHECKS.map((one) => lackOf(one, state));
    return lacks.includes(null) ? null : lacks.includes("data") ? "data" : "car";
  }
  if (!isMade(place)) return null;
  const offer = offerOf(place, state);
  if (offer === "NO_ANSWER") return "silent";
  if (offer === "NOT_FITTED" || offer === "NOT_KEPT") return "none";
  return offer === "NO_CHECK" ? "car" : offer === "NOT_IN_DATA" ? "data" : null;
}

/**
 * The steps to a page, each as it stands; none where the page has nothing for this car, and `lackOf` says why; null where
 * the page has what it shows.
 */
export function stepsTo(place: Place, state: SessionState): Step[] | null {
  if (lackOf(place, state) !== null) return [];
  if (place === "engine") {
    // It opens with the first of its checks that has something to show; until then the steps to them are the same.
    const all = ENGINE_CHECKS.map((one) => stepsTo(one, state));
    return all.includes(null) ? null : (all.find((steps) => steps !== null && steps.length > 0) ?? []);
  }
  // Professional has every car's sessions there, and opens one from a file (2027-01-01): no car is wanted for those.
  if (place === "sessions" && state.isPro) return null;
  const need = NEEDS[place];
  // The digital models are made of the data: with them there is the whole catalogue, and no car is waited for.
  if (need === "data") return state.data.state === "ready" ? null : [{ id: "data", state: "now" }];
  const { stage, named, model, part, survey } = state;
  const met = named !== null && stage >= 2;
  const engine = met && !isEngineAwaited(named);
  // Its blocks are known a moment after its engine is, and only then has a page of them what to show.
  const isThere = engine && survey !== null && (need === "car" || stage === 3);
  const trial = isMade(place) && isThere;
  // What is shown there is made with the car: it has to be in hand, and what decides its check to be known.
  const offer = isMade(place) ? offerOf(place, state) : null;
  const seen = isMade(place) ? seenOf(place, state) : null;
  const inHand = state.connected && state.here;
  if (need === "nothing" || (isThere && (!trial || seen !== null || (inHand && offer === "READY")))) return null;
  const done: Record<StepId, boolean> = {
    data: state.data.state === "ready" && part === null,
    cable: state.connected && (model !== null ? stage >= 1 : state.supply !== "none"),
    // The car has said who it is, though its part of the data may still be on its way; a digital model's is switched on here.
    ignition: trial ? inHand : met || (part !== null && (model === null || model.ignition)),
    engine: (engine || model !== null) && !(trial && offer === "ENGINE_NOT_STATED"),
    check: trial && offer !== null,
    gearbox: false,
  };
  const ids: StepId[] = [
    // Said only while it is to be done: it is done once for a month and more.
    ...(done.data ? [] : (["data"] as const)),
    "cable",
    "ignition",
    // A digital model has its engine from the start (2026-12-28).
    ...(model === null || !done.engine ? (["engine"] as const) : []),
    // A page of its blocks waits for their list alone, once the engine is known; and that wait is said too.
    ...(need === "check" || engine ? (["check"] as const) : []),
    // Asked for only where nothing the car says of itself tells it, and that is known after the check.
    ...(trial && offer === "GEARBOX_NOT_STATED" ? (["gearbox"] as const) : []),
  ];
  const now = ids.find((id) => !done[id]);
  return ids.map((id) => ({ id, state: done[id] ? "done" : id === now ? "now" : "later" }));
}
