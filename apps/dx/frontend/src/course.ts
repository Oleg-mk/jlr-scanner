import type {
  AdBlueOffer,
  AdBlueSnapshot,
  AlarmMemoryOffer,
  CrashRecordOffer,
  CylinderReading,
  FuelTrimOffer,
  FuelTrimSnapshot,
  GearboxOffer,
  GearboxSnapshot,
  GearsSnapshot,
  KeptAdBlue,
  KeptFuelTrim,
  KeptGearbox,
  KeptGears,
  KeptMisfire,
  KeptStopStart,
  KeptTimingChain,
  MisfireOffer,
  MisfireSnapshot,
  StopStartOffer,
  StopStartSnapshot,
  TerrainModesOffer,
  TimingChainOffer,
  TimingChainSnapshot,
} from "./contracts.generated";
import type { Named } from "./session";

/**
 * A check made with the car in hand while its page is open: the core repeats its reads, and the window looks. Seven go this
 * way: of the engine's own stops and starts (ADR-0055), of the misfires of its cylinders (ADR-0056), of what the automatic
 * gearbox has learned and of whether its gears engage (ADR-0057), of the mixture the engine burns (ADR-0058), of the fluid
 * that cleans its exhaust (ADR-0059), and of its timing chain (ADR-0067).
 */
interface Made {
  state: "IDLE" | "RUNNING" | "FINISHED";
  verdict: string | null;
}
export type Seen<S extends Made> = S | "failed" | null;

/** Which of them a car has, as the data say. */
export interface Offers {
  stopStartOffer: StopStartOffer;
  misfireOffer: MisfireOffer;
  gearboxOffer: GearboxOffer;
  /** The gearbox's page has a second check: whether every gear engages. */
  gearsOffer: boolean;
  fuelTrimOffer: FuelTrimOffer;
  adblueOffer: AdBlueOffer;
  chainOffer: TimingChainOffer;
  /** No check, but asked of the car as they are: what the airbags' block remembers of crashes (ADR-0060). */
  crashOffer: CrashRecordOffer;
  /** Nor this: what the body's block remembers of the alarm (ADR-0065). */
  alarmOffer: AlarmMemoryOffer;
  /** Nor this: on what ground the car was driven (ADR-0068). */
  terrainOffer: TerrainModesOffer;
}

/** Whether the core is making it, by what was last heard of it. */
export const isGoing = <S extends Pick<Made, "state">>(seen: S | "failed" | null): seen is S & { state: "RUNNING" } =>
  seen !== null && seen !== "failed" && seen.state === "RUNNING";

/** One that lost its car has no end of its own. */
export const withoutItsCar = <S extends { state: Made["state"]; verdict: "NO_ANSWER" | string | null }>(seen: Seen<S>): Seen<S> =>
  isGoing(seen) ? { ...seen, state: "FINISHED", verdict: "NO_ANSWER" } : seen;

/**
 * Every cylinder has been come to: until then what is known is of those read so far, and that there are none is not known. An
 * engine that has not said which it counts has come to none.
 */
export const isWhole = (cylinders: readonly CylinderReading[]): boolean => cylinders.length > 0 && cylinders.every(({ mark }) => mark !== "WAITING");

/** What the history keeps of a check is the last that came to its end: one only broken off after it takes nothing from it (2026-12-28). */
export const keptStopStart = (seen: Seen<StopStartSnapshot>, before: KeptStopStart | null): KeptStopStart | null =>
  seen === null || seen === "failed" || seen.verdict === null || seen.verdict === "ENDED" ? before : { verdict: seen.verdict, hindrances: seen.hindrances };
/** The misfires' is one when every cylinder was come to, or one that misfires was found. */
export const keptMisfire = (seen: Seen<MisfireSnapshot>, before: KeptMisfire | null): KeptMisfire | null =>
  seen === null || seen === "failed" || seen.verdict === null || !(isWhole(seen.cylinders) || seen.cylinders.some(({ mark }) => mark === "BAD"))
    ? before
    : { cylinders: seen.cylinders };
/** The gearbox's is one that has said something of its clutches, whether they had all learned or not. */
export const keptGearbox = (seen: Seen<GearboxSnapshot>, before: KeptGearbox | null): KeptGearbox | null =>
  seen === null || seen === "failed" || seen.finding === null || seen.finding === "NOT_TOLD"
    ? before
    : { finding: seen.finding, clutches: seen.clutches, outside: seen.outside, wear: seen.wear };
/** The gears' is one in which any of them has stayed in for its time, or was asked for in vain. */
export const keptGears = (seen: Seen<GearsSnapshot>, before: KeptGears | null): KeptGears | null =>
  seen === null || seen === "failed" || seen.finding === null || !seen.gears.some(({ mark }) => mark !== "WAITING") ? before : { finding: seen.finding, gears: seen.gears };
/** The mixture's is one that was made to its end, or that found the mixture off before it was broken off. */
export const keptFuelTrim = (seen: Seen<FuelTrimSnapshot>, before: KeptFuelTrim | null): KeptFuelTrim | null => {
  if (seen === null || seen === "failed" || seen.verdict === null || seen.finding === null || seen.finding === "NOT_TOLD") return before;
  const { verdict, finding, loads, speeds, rows, off, apart, after } = seen;
  return verdict === "DONE" || off !== null ? { verdict, finding, loads, speeds, rows, off, apart, after } : before;
};
/** The exhaust fluid's is one that has said something of the tank or of the catalyst, or a drive, whatever it came to. */
export const keptAdBlue = (seen: Seen<AdBlueSnapshot>, before: KeptAdBlue | null): KeptAdBlue | null =>
  seen === null || seen === "failed" || seen.finding === null || seen.finding === "NOT_TOLD" || seen.finding === "NOT_FITTED"
    ? before
    : { finding: seen.finding, level: seen.level, faults: seen.faults, drove: seen.road?.seconds ?? null };

/** The chain's is one in which its stretch was read: what an engine unknown or still cold has to say is of no chain. */
export const keptChain = (seen: Seen<TimingChainSnapshot>, before: KeptTimingChain | null): KeptTimingChain | null =>
  seen === null || seen === "failed" || seen.verdict === null || seen.stretch.value === null
    ? before
    : { verdict: seen.verdict, finding: seen.finding, stretch: seen.stretch.value, shift: seen.shift.value };

export interface Hands<S extends Made> {
  /** The car, where it is in hand and has been read; nothing is begun without it. */
  car: () => Named | null;
  /** A start and a stop reach the core in the order they were made. */
  start: (car: Named) => Promise<S>;
  look: () => Promise<S>;
  stop: () => Promise<S>;
  /** What was last heard of it, and where that is told. */
  seen: () => Seen<S>;
  tell: (seen: S | "failed") => void;
  /** Between two looks. */
  rest: () => Promise<void>;
  /** The session's own copy, once it is over. */
  keep: () => Promise<void>;
}

export class Course<S extends Made> {
  private isOpen = false;
  /** What an older run of it hears is told no more. */
  private run = 0;
  private isOn = false;

  constructor(private readonly hands: Hands<S>) {}

  /** The page is open: the check begins by itself where none was made of this car, or the last one was only broken off. */
  open(): void {
    this.isOpen = true;
    const seen = this.hands.seen();
    // One that still looks to be going while the core makes none has just been told to stop.
    const isBroken = isGoing(seen) || (seen !== null && seen !== "failed" && seen.verdict === "ENDED");
    if (seen === null || isBroken) void this.begin();
  }

  /** The page is closed, or its car is no longer read: the check ends with it, as the live reading does. */
  close(): void {
    this.isOpen = false;
    void this.end();
  }

  /** What was seen is not of this car as it is now: where the page is open, the check begins anew. */
  again(): void {
    if (this.isOpen) this.open();
  }

  /** Begin it, or begin it anew: the core repeats its reads and says how it stands and how it ended. */
  async begin(): Promise<void> {
    const car = this.hands.car();
    if (car === null || this.isOn) return;
    const mine = ++this.run;
    this.isOn = true;
    let seen: S | "failed";
    try {
      seen = await this.hands.start(car);
      while (mine === this.run && seen.state === "RUNNING") {
        this.hands.tell(seen);
        await this.hands.rest();
        if (mine !== this.run) return;
        seen = await this.hands.look();
      }
    } catch {
      seen = "failed";
    }
    if (mine !== this.run) return;
    this.isOn = false;
    this.hands.tell(seen);
    await this.hands.keep();
  }

  /** «Зупинити», and the page that closes. */
  async end(): Promise<void> {
    if (!this.isOn) return;
    this.isOn = false;
    this.run += 1;
    const seen = await this.hands.stop().catch(() => null);
    // One that is over already keeps how it ended; another car's check is not this one's.
    if (seen !== null && !this.isOn && isGoing(this.hands.seen())) this.hands.tell(seen);
    await this.hands.keep();
  }
}
