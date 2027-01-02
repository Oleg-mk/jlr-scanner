import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { enginesOf } from "./engines";
import { CRASHED, LAST_FAULTS, SHORT_OF_FUEL, SILENT_LINE, SLIPPING_GEARBOX, SUCKS_AIR, WORN_GEARBOX, YOUNG_GEARBOX } from "./model";
import { BATTERY_GONE_AFTER, CarSession, supplyAfter, type Pace, type SessionState } from "./session";
import { keptSession, sessResult } from "./sessionsView";
import { BLOCKS, block, CODE, code, CONFIGURATION, DISCOVERY, fake, gone, keptOf, named, OTHER, read, silent, sky, VIN, type Fake } from "./test/fake";
import { language, setLanguage } from "./words";

const QUICK: Pace = { watch: 5, follow: 1, askAgain: 5, askFor: 60, volts: 5, restart: 1 };
let session: CarSession;
const begin = (car: Fake) => {
  session = new CarSession(car.core, QUICK);
  session.start();
};
const when = async (what: (state: SessionState) => boolean, ms = 3_000): Promise<SessionState> => {
  const end = Date.now() + ms;
  while (!what(session.getState())) {
    if (Date.now() > end) throw new Error(`never: ${JSON.stringify({ ...session.getState(), order: 0, cars: 0, programmes: 0, survey: 0 })}`);
    await new Promise((go) => setTimeout(go, 2));
  }
  return session.getState();
};
const read3 = (state: SessionState) => state.stage === 3;
/** One reading of the voltage under a battery's, and the next ones see it again; the core's link to the car moves with it. */
const dip = (car: Fake) => {
  const { voltage } = car.core;
  car.core.voltage = async () => {
    car.core.voltage = voltage;
    car.set({ millivolts: 1_200 });
    const low = await voltage();
    car.set({ millivolts: 12_600 });
    return low;
  };
};
/** The engine of a car that does not name it: nothing is read before the person has chosen it. */
const engineOf = async (id: string) => {
  const { named } = await when((state) => state.doing === "engine");
  await session.chooseEngine(enginesOf(named!.car).find((engine) => engine.id === id)!);
};
const reads = (car: Fake) => car.asked.filter((what) => !["look", "data", "cars"].includes(what));

beforeEach(() => window.localStorage.clear());
// A test of a kept session begins none.
afterEach(() => (session as CarSession | undefined)?.stop());

describe("a car on the cable", () => {
  it("is met, named, and checked to the end with nothing asked of a person", async () => {
    const car = fake();
    begin(car);
    await when((state) => state.data.state === "ready");
    expect(session.getState().stage).toBe(0);
    car.set({ cable: "ADAPTER_DETECTED" });
    const state = await when(read3);
    expect(state.named).toMatchObject({ vin: VIN, year: 2011, car: { key: "L319 MY10", model: "Discovery 4" }, engine: { kind: "V8NA" } });
    expect(reads(car)).toEqual([
      "connect",
      "identify",
      "new session",
      "survey L319 MY10 V8NA -",
      "configuration",
      // By the lines of the drawing; the block behind the gateway and the one that is woken through another are not asked.
      "codes ABS",
      "codes PCM",
      "codes RLM",
      // What the block with a code keeps with it: asked beside what follows, and waited for at the end.
      "records PCM",
      "mileage",
      // Of the blocks that answered, the one the data say keeps the battery's values.
      "battery PCM",
      "records?",
      "keep",
    ]);
    expect(state.asked).toBe(BLOCKS.length);
    expect(state.mileage?.readings).toHaveLength(2);
    expect(state.battery?.readings).toHaveLength(4);
    // Nothing that changes a car, and no consent to it, followed from the cable.
    expect(car.asked.filter((what) => /clear|consent|behind/.test(what))).toEqual([]);
  });

  it("is asked again while it says nothing, for a while and no longer, and then when the person asks", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", identity: () => named(null, null) });
    begin(car);
    await when((state) => state.naming === "silent");
    const asked = car.asked.filter((what) => what === "identify").length;
    expect(asked).toBeGreaterThan(2);
    await new Promise((go) => setTimeout(go, 80));
    expect(car.asked.filter((what) => what === "identify")).toHaveLength(asked);
    expect(session.getState().stage).toBe(1);
    car.set({ identity: () => named(VIN, DISCOVERY) });
    session.askAgain();
    await when(read3);
  });

  it("that was read stays read where its copy cannot be kept, and a window opened twice looks for one cable", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    car.core.keepSession = () => Promise.reject(new Error("the disk is full"));
    session = new CarSession(car.core, QUICK);
    session.start();
    session.stop();
    session.start();
    await when(read3);
    await new Promise((go) => setTimeout(go, 30));
    expect(session.getState()).toMatchObject({ stage: 3, named: { vin: VIN } });
    expect(car.asked.filter((what) => what === "connect")).toHaveLength(1);
    expect(car.asked.filter((what) => what === "codes ABS")).toHaveLength(1);
  });

  it("that the data do not hold is left to the person, with its number said", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", identity: () => named("SALZZZZZZZZ000000", null) });
    begin(car);
    const state = await when((now) => now.naming === "stranger");
    expect(state.stranger).toBe("SALZZZZZZZZ000000");
    expect(car.asked).not.toContain("configuration");
    const discovery = state.cars.find((one) => one.key === "L319 MY12")!;
    await session.choose(discovery);
    await engineOf("306DT");
    expect(session.getState()).toMatchObject({ stage: 3, named: { vin: "SALZZZZZZZZ000000", car: { key: "L319 MY12" }, engine: { id: "306DT" } } });
  });

  it("taken off the cable in the middle of a check leaves no half of a result", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", answers: { PCM: gone("PCM") } });
    begin(car);
    await when(() => car.asked.includes("codes PCM"));
    car.set({ cable: "NO_ADAPTER" });
    const state = await when((now) => now.stage === 0 && !now.connected);
    expect(state.answers.size).toBe(0);
    expect(state.named).toBeNull();
    expect(car.asked).not.toContain("codes RLM");
    // Back on the cable it is read anew, from its number on.
    car.set({ cable: "ADAPTER_DETECTED", answers: {} });
    await when(read3);
  });

  it("off the cable after the check keeps what was read, and back on it is not read again", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    begin(car);
    await when(read3);
    car.set({ cable: "NO_ADAPTER" });
    expect(await when((state) => !state.connected)).toMatchObject({ stage: 3, named: { vin: VIN } });
    const before = car.asked.filter((what) => what.startsWith("codes")).length;
    car.set({ cable: "ADAPTER_DETECTED" });
    await when((state) => state.connected);
    await new Promise((go) => setTimeout(go, 40));
    expect(session.getState().stage).toBe(3);
    expect(car.asked.filter((what) => what.startsWith("codes"))).toHaveLength(before);
    // Another car on the same cable is another session.
    car.set({ cable: "NO_ADAPTER", identity: () => named("SALLAAA43CA000000", { ...DISCOVERY, yearBreakpoint: "MY12" }) });
    await when((state) => !state.connected);
    car.set({ cable: "ADAPTER_DETECTED" });
    await when((state) => state.stage === 3 && state.named?.car.key === "L319 MY12");
  });

  it("waits for the data before it is asked anything", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", data: "NOT_LOADED" });
    begin(car);
    await when((state) => state.connected && state.data.state === "absent");
    await new Promise((go) => setTimeout(go, 30));
    expect(car.asked).not.toContain("identify");
    car.set({ data: "LOADED" });
    await session.chooseData("Файл");
    await when(read3);
    expect(window.localStorage.getItem("prowlone-dx.data")).toBe("C:/chosen.zip");
  });
});

describe("the data from our server", () => {
  const startWith = (car: Fake, server: ReturnType<typeof sky>) => {
    session = new CarSession(car.core, QUICK, server.cloud);
    session.start();
  };
  const nothingYet = () => fake({ data: "NOT_LOADED", copy: [] });

  it("come for a code with the models it opens, and the car is then read with no server", async () => {
    const [car, server] = [nothingYet(), sky()];
    startWith(car, server);
    await when((state) => state.data.state === "absent");
    await session.enterCode(" k7qf 9m2t-xr4d-8ohv ");
    expect(session.getState().data.state).toBe("ready");
    expect(server.asked).toEqual(["card K7QF9M2TXR4D80HV", "part contents", "part overview", "part common", "part programme/L319"]);
    expect(window.localStorage.getItem("prowlone-dx.code")).toBe("K7QF9M2TXR4D80HV");
    server.set({ refuses: "offline" });
    car.set({ cable: "ADAPTER_DETECTED" });
    expect((await when(read3)).named?.vin).toBe(VIN);
    expect(server.asked).toHaveLength(5);
  });

  it("are asked for one model, the car's own, once the car has named itself", async () => {
    const [car, server] = [nothingYet(), sky({ models: null })];
    startWith(car, server);
    await when((state) => state.data.state === "absent");
    await session.enterCode(CODE);
    expect(server.asked).not.toContain("part programme/L319");
    car.set({ cable: "ADAPTER_DETECTED" });
    await when(read3);
    expect(server.asked.at(-1)).toBe("part programme/L319");
    // The engine's words of the number are in that part: it is read again before the blocks are asked.
    const [first, again, survey] = ["identify", `decode ${VIN}`, "survey L319 MY10 V8NA -"].map((what) => car.asked.indexOf(what));
    expect([first >= 0, again > first, survey > again]).toEqual([true, true, true]);
  });

  it("are asked for the model of a session's file, and its codes have their words then (2027-01-01)", async () => {
    window.localStorage.setItem("prowlone-dx.code", CODE);
    const began = new Date(2026, 10, 25);
    const file = { state: "OPENED", session: keptOf(began, OTHER, "MY12", [["PCM", "P0335-00"]]) } as const;
    const [car, server] = [fake({ data: "NOT_LOADED", copy: ["contents", "overview", "common"], file }), sky({ models: null })];
    startWith(car, server);
    await when((state) => state.data.state === "ready");
    expect(await session.openFile("Файл")).toBe(`k${began.getTime()}`);
    expect(server.asked.at(-1)).toBe("part programme/L319");
    expect(session.getState().opened.map((one) => one.codes[0].dtc.description)).toEqual(["The words of P0335"]);
    // Where the server does not give it, the session is opened all the same, and its codes have their numbers alone.
    const [bare, away] = [fake({ data: "NOT_LOADED", copy: ["contents", "overview", "common"], file }), sky({ refuses: "offline" })];
    session.stop();
    startWith(bare, away);
    await when((state) => state.data.state === "ready");
    await session.openFile("Файл");
    expect(session.getState().opened.map((one) => one.codes[0].dtc.description)).toEqual([null]);
  });

  it("that did not come are said with why, and come at the person's word", async () => {
    const [car, server] = [nothingYet(), sky({ models: null, refuses: "offline" })];
    startWith(car, server);
    await when((state) => state.data.state === "absent");
    await session.enterCode("K7QF");
    expect(session.getState().data).toMatchObject({ state: "withheld", why: "unknown", code: "K7QF" });
    expect(server.asked).toEqual([]);
    await session.enterCode(CODE);
    expect(session.getState().data).toMatchObject({ state: "withheld", why: "offline", code: CODE });
    server.set({ refuses: undefined });
    await session.enterCode(CODE);
    server.set({ refuses: "model", models: ["L405"] });
    car.set({ cable: "ADAPTER_DETECTED" });
    const state = await when(({ part }) => part?.why != null);
    expect(state.part).toMatchObject({ why: "model", models: ["L405"], named: { car: { programme: "L319" } } });
    expect(car.asked.some((what) => what.startsWith("survey"))).toBe(false);
    server.set({ refuses: undefined });
    await session.bringAgain();
    await when(read3);
  });

  it("are opened at the next start as they are, and asked of the server first where they do not open", async () => {
    window.localStorage.setItem("prowlone-dx.code", "K7QF9M2TXR4D80HV");
    const [car, server] = [fake({ data: "NOT_LOADED", copy: ["contents", "overview", "common"] }), sky({ refuses: "offline" })];
    startWith(car, server);
    await when((state) => state.data.state === "ready");
    session.stop();
    const [bare, answers] = [nothingYet(), sky()];
    startWith(bare, answers);
    await when((state) => state.data.state === "ready");
    expect(bare.asked.filter((what) => what === "open copy")).toHaveLength(2);
    expect(answers.asked[0]).toBe("card K7QF9M2TXR4D80HV");
  });

  it("of a newer edition are brought at the start and opened at once, while no car is in hand (2026-12-27)", async () => {
    window.localStorage.setItem("prowlone-dx.code", "K7QF9M2TXR4D80HV");
    const mine = { data: "NOT_LOADED", copy: ["contents", "overview", "common"], newer: "second" } as const;
    const opened = (car: Fake) => car.asked.filter((what) => what === "open copy").length;
    const [car, server] = [fake({ ...mine, copy: [...mine.copy] }), sky()];
    startWith(car, server);
    await when(() => opened(car) === 2);
    expect(server.asked).toEqual(["card K7QF9M2TXR4D80HV", "part second contents", "part second overview", "part second common"]);
    await when((state) => state.data.state === "ready" && state.cars.length > 0);
    session.stop();
    // With a car on the cable by then its check goes on with the data it began with; they open at the next start.
    const [busy, again] = [fake({ ...mine, copy: [...mine.copy, "programme/L319"], cable: "ADAPTER_DETECTED" }), sky()];
    startWith(busy, again);
    await when(read3);
    expect(again.asked).toHaveLength(4);
    expect(opened(busy)).toBe(1);
  });
});

describe("a line on which nobody answers", () => {
  it("is listened to, and not told of two blocks", async () => {
    const car = fake({
      cable: "ADAPTER_DETECTED",
      answers: { ABS: silent("ABS"), PCM: silent("PCM"), RLM: silent("RLM") },
    });
    begin(car);
    const state = await when(read3);
    expect(car.asked).toContain("listen hs-can 3");
    expect(state.quiet).toMatchObject([{ route: "hs-can", asked: 3, heard: { frames: 0 } }]);
    session.stop();
    const two = fake({ cable: "ADAPTER_DETECTED", blocks: [block("ABS"), block("PCM")], answers: { ABS: silent("ABS"), PCM: silent("PCM") } });
    begin(two);
    expect((await when(read3)).quiet).toEqual([]);
  });
});

describe("the engine", () => {
  const identity = named(VIN, { ...DISCOVERY, powertrain: null });
  /** A car whose number says nothing of its engine: the year had four. */
  const unnamed = () => ({ ...identity, decoded: { ...identity.decoded!, attributes: [], suggestedPowertrain: null } });

  it("is chosen before anything is read, and asked once of a car (2026-12-27)", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", identity: unnamed });
    begin(car);
    const state = await when((now) => now.doing === "engine");
    expect(state).toMatchObject({ stage: 2, named: { engine: null, car: { key: "L319 MY10" } } });
    // The car was asked its number, and nothing more; and its blocks are not looked up without the engine: that list would
    // be thrown away, and the choice would wait till it is made.
    expect(reads(car)).toEqual(["connect", "identify", "new session"]);
    await engineOf("306DT");
    expect(session.getState()).toMatchObject({ stage: 3, named: { engine: { id: "306DT" }, chosen: true } });
    expect(reads(car).filter((what) => what.startsWith("codes"))).toEqual(["codes ABS", "codes PCM", "codes RLM"]);
    // The same car at the next start of the program: the person has told it already.
    session.stop();
    const next = fake({ cable: "ADAPTER_DETECTED", identity: unnamed });
    begin(next);
    expect((await when(read3)).named).toMatchObject({ engine: { id: "306DT" }, chosen: true });
    // Another car of the model is asked about anew.
    session.stop();
    const other = named(OTHER, { ...DISCOVERY, powertrain: null });
    begin(fake({ cable: "ADAPTER_DETECTED", identity: () => ({ ...other, decoded: { ...other.decoded!, attributes: [], suggestedPowertrain: null } }) }));
    await when((now) => now.doing === "engine");
  });

  it("whose number says no more than its kind is asked for all the same: the year had two such", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", identity: () => ({ ...identity, decoded: { ...identity.decoded!, attributes: [], suggestedPowertrain: "V6DIESEL" } }) });
    begin(car);
    await when((now) => now.doing === "engine");
    expect(car.asked.filter((what) => /^(configuration|codes)/.test(what))).toEqual([]);
    await engineOf("306DT");
    expect((await when(read3)).named).toMatchObject({ engine: { id: "306DT" }, chosen: true });
    expect(car.asked.filter((what) => what.startsWith("survey")).at(-1)).toBe("survey L319 MY10 V6DIESEL 3L");
  });

  it("chosen anew after the check opens what waited for it, and asks nobody twice", async () => {
    const waiting = block("PCM", {
      applicability: "INSUFFICIENT_CONTEXT",
      requestId: null,
      dtcRead: { status: "NOT_APPLICABLE", reasons: ["the vehicle description lacks a detail"] },
    });
    const car = fake({
      cable: "ADAPTER_DETECTED",
      identity: unnamed,
      blocks: [block("ABS"), waiting],
      // A copy in another block answers, and decides nothing.
      configuration: { ...CONFIGURATION, reads: CONFIGURATION.reads.map((one) => ({ ...one, ecuFamily: "IPC", role: "copy" })) },
    });
    begin(car);
    // The first engine is one the data have no block for.
    await engineOf("406PN");
    const state = await when(read3);
    expect(car.asked).not.toContain("codes PCM");
    // The engine block gave nothing: the live page opens with nothing chosen.
    await session.openLive();
    expect(session.getState().live?.set).toEqual([]);
    session.closeLive();
    // The configuration is kept by a block that waited too: it is read now, and once.
    car.set({ blocks: [block("ABS"), BLOCKS.find((one) => one.ecuFamily === "PCM")!], configuration: CONFIGURATION });
    const diesel = enginesOf(state.named!.car).find((one) => one.id === "306DT")!;
    await session.chooseEngine(diesel);
    expect(car.asked).toContain("survey L319 MY10 V6DIESEL 3L");
    expect(car.asked.filter((what) => what.startsWith("codes"))).toEqual(["codes ABS", "codes PCM"]);
    expect(car.asked.filter((what) => what === "configuration")).toHaveLength(2);
    expect(session.getState()).toMatchObject({ stage: 3, named: { engine: { id: "306DT" }, chosen: true } });
    // With the engine its block answered: the live page's set is made anew, on the engine's two speeds.
    await session.openLive();
    expect(session.getState().live?.dial).toEqual({ rpm: "PCM|0xF40C|Engine speed", speed: "PCM|0xF40D|Vehicle speed" });
    session.closeLive();
    // The car read again keeps the engine the person has settled.
    await session.recheck();
    await when(read3);
    expect(session.getState().named).toMatchObject({ engine: { id: "306DT" }, chosen: true });
  });
});

describe("what a person has confirmed", () => {
  it("is consented to for that operation alone, and ends with it whatever came of it", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    begin(car);
    await when(read3);
    const results = await session.clear(["PCM"], session.basis());
    expect(results).toHaveLength(1);
    const from = car.asked.indexOf("consent on");
    expect(car.asked.slice(from).filter((what) => what !== "look")).toEqual(["consent on", "clear PCM", "consent off", "keep"]);
    const state = session.getState();
    expect(state.answers.get("PCM")?.dtcs).toEqual([]);
    expect(state.cleared.get("PCM")?.found.map((one) => one.code)).toEqual(["P0171"]);
    car.set({
      clear: () => {
        throw new Error("the cable went");
      },
    });
    await expect(session.clear(["PCM"], session.basis())).rejects.toThrow("the cable went");
    expect(car.asked.filter((what) => what.startsWith("consent")).slice(-2)).toEqual(["consent on", "consent off"]);
  });

  it("keeps the codes of a block that refused", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", clear: () => ({ state: "REFUSED", codesAfter: null, refusal: "ConditionsNotCorrect" }) });
    begin(car);
    await when(read3);
    await session.clear(["PCM"], session.basis());
    expect(session.getState().answers.get("PCM")?.dtcs).toHaveLength(1);
    expect(session.getState().cleared.size).toBe(0);
  });

  it("reads the blocks behind a gateway under the same consent", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    begin(car);
    await when(read3);
    await session.readBehindGateway("SUB_MOST", session.basis());
    const from = car.asked.indexOf("consent on");
    expect(car.asked.slice(from).filter((what) => what !== "look")).toEqual(["consent on", "behind SUB_MOST", "behind?", "consent off", "keep"]);
    expect(session.getState().behind.get("TEL")?.outcome).toBe("ANSWERED");
    expect(session.getState().gateway).toBeNull();
  });
});

describe("the live values", () => {
  it("stop by themselves where every block refuses, and ask anew what is added", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", refused: ["0xF40C", "0xF40D", "0xF405", "0xF404"] });
    begin(car);
    await when(read3);
    await session.openLive();
    const refused = await when((state) => state.live?.halt === "refused");
    expect(refused.live?.entries.every((entry) => entry.dropped)).toBe(true);
    session.liveChoose("PCM|0xDD01|Total distance", true);
    const read = await when((state) => state.live?.kept["PCM|0xDD01|Total distance"]?.value?.value === "150134");
    expect(read.live?.halt).toBeNull();
    expect(car.asked.filter((what) => what.startsWith("live"))).toEqual([
      "live PCM 0xF40C, PCM 0xF40D, PCM 0xF405, PCM 0xF404",
      "live PCM 0xF40C, PCM 0xF40D, PCM 0xF405, PCM 0xF404, PCM 0xDD01",
    ]);
    // Taken out again, the set is read anew; every block refuses it, so it stops by itself, and closing the page asks nothing more.
    session.liveChoose("PCM|0xDD01|Total distance", false);
    await when((state) => car.asked.filter((what) => what.startsWith("live PCM")).length === 3 && state.live?.halt === "refused");
    session.closeLive();
    await new Promise((go) => setTimeout(go, 20));
    expect(car.asked.filter((what) => what.startsWith("live"))).toHaveLength(3);
  });

  it("keeps the last minute and the smallest and largest of a parameter across a new start", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    begin(car);
    await when(read3);
    await session.openLive();
    const rpm = "PCM|0xF40C|Engine speed";
    await when((state) => (state.live?.kept[rpm]?.hist.length ?? 0) >= 5);
    session.liveChoose("PCM|0xDD01|Total distance", true);
    await when(() => car.asked.filter((what) => what.startsWith("live PCM")).length === 2);
    const after = await when((state) => (state.live?.kept["PCM|0xDD01|Total distance"]?.hist.length ?? 0) >= 2);
    const kept = after.live?.kept[rpm];
    // The engine speed grew by ten each round; the new start began at 750 again, and the largest of the first stands.
    expect(kept?.min).toBe(750);
    expect(kept?.max).toBeGreaterThanOrEqual(790);
    const times = kept?.hist.map(([at]) => at) ?? [];
    expect(times).toEqual([...times].sort((a, b) => a - b));
    session.closeLive();
  });
});

describe("the digital model", () => {
  it("is the model with what was chosen from the press on, however long the core takes to put it on (2026-12-28)", async () => {
    const car = fake();
    begin(car);
    const { cars } = await when((state) => state.data.state === "ready");
    await session.connectModel(cars.find((one) => one.key === "L319 MY10")!);
    const put = car.core.connectModel;
    car.core.connectModel = async (...asked) => {
      await new Promise((go) => setTimeout(go, 40));
      return put(...asked);
    };
    // The ignition goes on before the core has answered: the banner over the page kept the scenario of before.
    void session.setScenario(997);
    void session.switchIgnition(true);
    await when((state) => state.stage === 3);
    expect(session.getState().model).toMatchObject({ scenario: 997, ignition: true });
    void session.setLowBattery(true);
    void session.setScenario(3);
    expect(session.getState().model).toMatchObject({ scenario: 3, lowBattery: true, ignition: true });
    await when((state) => state.stage === 3 && car.asked.includes("model 3 low"));
    expect(session.getState().model).toMatchObject({ scenario: 3, lowBattery: true, ignition: true });
  });

  it("is the one pressed last, however long the one before it takes to be put together (2026-12-28)", async () => {
    const car = fake();
    begin(car);
    const { cars } = await when((state) => state.data.state === "ready");
    const [first, last] = ["L319 MY10", "L319 MY12"].map((key) => cars.find((one) => one.key === key)!);
    const { survey } = car.core;
    let looking = false;
    car.core.survey = async (context) => {
      looking = true;
      if (context.yearBreakpoint === "MY10") await new Promise((go) => setTimeout(go, 40));
      return survey(context);
    };
    const one = session.connectModel(first);
    await when(() => looking);
    await Promise.all([one, session.connectModel(last)]);
    expect(session.getState()).toMatchObject({ connected: true, stage: 1, model: { car: { key: "L319 MY12" } } });
    // The core has it on too: what stands there is the car it was told of last, and it was put on once.
    expect(car.asked.filter((what) => what.startsWith("survey")).at(-1)).toMatch(/^survey L319 MY12/);
    expect(car.asked.filter((what) => what.startsWith("model"))).toEqual(["model 1"]);
  });

  it("takes on what was chosen while the core was busy with its blocks (2026-12-28)", async () => {
    const car = fake();
    begin(car);
    const { cars } = await when((state) => state.data.state === "ready");
    await session.connectModel(cars.find((one) => one.key === "L319 MY10")!);
    const put = car.core.connectModel;
    let refusals = 2;
    car.core.connectModel = async (...asked) => {
      const seen = await put(...asked);
      // As the core: while the blocks are looked up it changes nothing, and says that what was on is on.
      return refusals-- > 0 ? { ...seen, error: { code: "SESSION_BUSY", message: "", technicalDetails: null } } : seen;
    };
    await session.setScenario(7);
    expect(refusals).toBe(-1);
    expect(session.getState()).toMatchObject({ connected: true, model: { scenario: 7 } });
  });

  it("is told which of the car's engines it has: the kind alone does not tell a 2.7 from a 3.0 (2027-01-02)", async () => {
    const car = fake();
    begin(car);
    const { cars } = await when((state) => state.data.state === "ready");
    const told: unknown[] = [];
    const put = car.core.connectModel;
    car.core.connectModel = (...asked) => {
      told.push(asked[2]);
      return put(...asked);
    };
    const discovery = cars.find((one) => one.key === "L319 MY10")!;
    for (const id of ["306DT", "276DT"]) await session.connectModel(discovery, enginesOf(discovery).find((one) => one.id === id)!);
    expect(told).toEqual(["306DT", "276DT"]);
  });

  it("stands in place of a cable, is met as a car is, and goes without a trace", async () => {
    const car = fake({ answers: { PCM: read("PCM", { dtcs: [code("P0171-00")] }) } });
    begin(car);
    const { cars } = await when((state) => state.data.state === "ready");
    await session.connectModel(cars.find((one) => one.key === "L319 MY10")!);
    expect(session.getState()).toMatchObject({ connected: true, stage: 1, model: { ignition: false, scenario: 1 } });
    expect(car.asked).not.toContain("identify");
    await session.switchIgnition(true);
    expect(session.getState()).toMatchObject({ stage: 3, named: { vin: VIN } });
    await session.setScenario(7);
    expect(car.asked).toContain("model 7");
    expect(session.getState()).toMatchObject({ stage: 3, model: { scenario: 7, ignition: true } });
    await session.setLowBattery(true);
    expect(car.asked).toContain("model 7 low");
    expect(session.getState().stage).toBe(3);
    await session.switchIgnition(false);
    expect(session.getState()).toMatchObject({ stage: 1, named: null, model: { ignition: false } });
    await session.disconnectModel();
    expect(session.getState()).toMatchObject({ stage: 0, model: null, connected: false });
  });

  it("taken off gives its place back to the car on the cable, which is checked again, as the window says (2026-12-28)", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    begin(car);
    const { cars } = await when(read3);
    const times = (what: string) => car.asked.filter((one) => one === what).length;
    // What was read of the car stays in its history.
    expect([times("identify"), times("codes ABS"), times("keep") > 0]).toEqual([1, 1, true]);
    await session.connectModel(cars.find((one) => one.key === "L319 MY12")!);
    expect(session.getState()).toMatchObject({ connected: true, named: null, model: { car: { key: "L319 MY12" } } });
    // The cable is in the car all the while: the core finds it again once the model has gone.
    car.set({ cable: "ADAPTER_DETECTED" });
    await session.disconnectModel();
    expect(await when(read3)).toMatchObject({ model: null, named: { vin: VIN, car: { key: "L319 MY10" } } });
    expect([times("identify"), times("codes ABS")]).toEqual([2, 2]);
  });

  it("is the car that was chosen also where the car cannot name itself, and has its engine from the start (2026-12-28)", async () => {
    const car = fake({ identity: () => named(null, null) });
    begin(car);
    const { cars } = await when((state) => state.data.state === "ready");
    await session.connectModel(cars[0]);
    const { engine } = session.getState().model!;
    expect(engine).toEqual(enginesOf(cars[0]).find((one) => one.kind !== null));
    await session.switchIgnition(true);
    expect(session.getState()).toMatchObject({ stage: 3, named: { vin: null, car: { key: "L319 MY05", model: "Discovery 3" }, engine } });
    // Another of its engines is another model: it is read anew with that one, and does not stop to ask.
    const next = enginesOf(cars[0]).find((one) => one.id === "276DT")!;
    expect(next.id).not.toBe(engine?.id);
    await session.chooseEngine(next);
    expect(session.getState()).toMatchObject({ stage: 3, model: { engine: next, ignition: true }, named: { engine: next } });
  });

  it("goes on with what was pressed while it was being put together, and with what is wrong for the next car (2026-12-28)", async () => {
    const car = fake();
    begin(car);
    const { cars } = await when((state) => state.data.state === "ready");
    const [first, last] = ["L319 MY10", "L319 MY12"].map((key) => cars.find((one) => one.key === key)!);
    void session.connectModel(first);
    void session.setScenario(5);
    void session.setLowBattery(true);
    void session.switchIgnition(true);
    await when((state) => state.stage === 3);
    expect(session.getState().model).toMatchObject({ car: first, scenario: 5, lowBattery: true, ignition: true });
    expect(car.asked.filter((what) => what.startsWith("model"))).toEqual(["model 5 low"]);
    await session.connectModel(last);
    expect(session.getState()).toMatchObject({ stage: 1, model: { car: last, scenario: 5, lowBattery: true, ignition: false } });
  });

  it("falls back to its last set of faults where the next car cannot show what is wrong (2026-12-28)", async () => {
    const car = fake();
    begin(car);
    const { cars } = await when((state) => state.data.state === "ready");
    const [first, last] = ["L319 MY10", "L319 MY12"].map((key) => cars.find((one) => one.key === key)!);
    await session.connectModel(first);
    await session.setScenario(12);
    await session.setScenario(SILENT_LINE);
    // Its blocks are known by now, and there are not enough of them on that line.
    await session.connectModel(last);
    expect(session.getState().model).toMatchObject({ car: last, scenario: 12, faults: 12, shows: { silent: false } });
    expect(car.asked.filter((what) => what.startsWith("model")).at(-1)).toBe("model 12");
  });

  it("is asked which checks it has as it stands: how it is equipped the core knows only then (2027-01-02)", async () => {
    const car = fake();
    // Of any car of this year it may be; of the one that stands there it is not.
    car.core.crashOffer = async () => (car.asked.at(-1)?.startsWith("model") ? "NO_CHECK" : "READY");
    begin(car);
    const { cars } = await when((state) => state.data.state === "ready");
    await session.connectModel(cars.find((one) => one.key === "L319 MY10")!);
    expect(session.getState()).toMatchObject({ stage: 1, connected: true, model: { shows: { crashes: false } } });
    expect(car.asked.filter((what) => what.startsWith("model"))).toEqual(["model 1"]);
    // What it cannot show cannot be wrong with it, whatever was wrong with the one before.
    await session.setScenario(CRASHED);
    await session.connectModel(cars.find((one) => one.key === "L319 MY12")!);
    expect(session.getState()).toMatchObject({ connected: true, model: { scenario: 1 } });
    expect(car.asked.filter((what) => what.startsWith("model")).at(-1)).toBe("model 1");
  });

  it("has a worn clutch, or one that is still learning, where SDD has the check of its gearbox, and nowhere else (ADR-0057)", async () => {
    const car = fake({ gearboxOffer: ({ context }) => (context.yearBreakpoint === "MY10" ? "READY" : "NO_CHECK") });
    begin(car);
    const { cars } = await when((state) => state.data.state === "ready");
    const [first, last] = ["L319 MY10", "L319 MY12"].map((key) => cars.find((one) => one.key === key)!);
    await session.connectModel(first);
    expect(session.getState().model?.shows?.gearbox).toBe(true);
    await session.setScenario(WORN_GEARBOX);
    await session.setScenario(YOUNG_GEARBOX);
    expect(car.asked.filter((what) => what.startsWith("model")).slice(-2)).toEqual(["model 996", "model 995"]);
    // Its numbers are none of the sets of faults.
    expect([WORN_GEARBOX, YOUNG_GEARBOX].filter((one) => one <= LAST_FAULTS)).toEqual([]);
    await session.connectModel(last);
    expect(session.getState().model).toMatchObject({ car: last, scenario: 1, shows: { gearbox: false } });
  });

  it("has a gear that does not engage where SDD has the check of its gears, and nowhere else (ADR-0057, 2026-12-30)", async () => {
    const car = fake({ gearsOffer: ({ context }) => context.yearBreakpoint === "MY10" });
    begin(car);
    const { cars } = await when((state) => state.data.state === "ready");
    const [first, last] = ["L319 MY10", "L319 MY12"].map((key) => cars.find((one) => one.key === key)!);
    await session.connectModel(first);
    await session.setScenario(SLIPPING_GEARBOX);
    expect(car.asked.filter((what) => what.startsWith("model")).at(-1)).toBe("model 990");
    expect(SLIPPING_GEARBOX).toBeGreaterThan(LAST_FAULTS);
    await session.connectModel(last);
    expect(session.getState().model).toMatchObject({ car: last, scenario: 1, shows: { gearbox: true, gears: false } });
  });

  it("sucks in air, or is short of fuel, where SDD has the check of its mixture, and nowhere else (ADR-0058)", async () => {
    const car = fake({ fuelTrimOffer: ({ yearBreakpoint }) => (yearBreakpoint === "MY10" ? "READY" : "NO_CHECK") });
    begin(car);
    const { cars } = await when((state) => state.data.state === "ready");
    const [first, last] = ["L319 MY10", "L319 MY12"].map((key) => cars.find((one) => one.key === key)!);
    await session.connectModel(first);
    await session.setScenario(SUCKS_AIR);
    await session.setScenario(SHORT_OF_FUEL);
    expect(car.asked.filter((what) => what.startsWith("model")).slice(-2)).toEqual(["model 993", "model 994"]);
    expect([SUCKS_AIR, SHORT_OF_FUEL].filter((one) => one <= LAST_FAULTS)).toEqual([]);
    await session.connectModel(last);
    expect(session.getState().model).toMatchObject({ car: last, scenario: 1, shows: { mixture: false } });
  });

  it("has none of the checks SDD makes by the engine where SDD has no word for that engine (2026-12-29)", async () => {
    const car = fake();
    begin(car);
    const { cars } = await when((state) => state.data.state === "ready");
    const [first] = cars;
    await session.connectModel(first, { ...enginesOf(first)[0], id: "AJ200D", kind: null });
    expect(session.getState().model?.shows).toMatchObject({ misfire: false, mixture: false, slow: true });
  });
});

describe("an engine SDD has no word for", () => {
  it("has none of SDD's checks, and nobody is sent to choose it again (2026-12-29)", async () => {
    // The data ask for the engine by its word: without one nothing a person does would open the page.
    const asks = ({ powertrain }: { powertrain: string | null }) => (powertrain === null ? "ENGINE_NOT_STATED" : "READY");
    const car = fake({ cable: "ADAPTER_DETECTED", stopStartOffer: ({ context }) => asks(context), misfireOffer: asks, gearboxOffer: ({ context }) => asks(context), fuelTrimOffer: asks, chainOffer: ({ context }) => asks(context), adblueOffer: ({ context }) => asks(context) });
    begin(car);
    const { named: met } = await when((state) => read3(state) && state.fuelTrimOffer !== null);
    expect(session.getState()).toMatchObject({ stopStartOffer: "READY", misfireOffer: "READY", gearboxOffer: "READY", fuelTrimOffer: "READY", chainOffer: "READY", adblueOffer: "READY" });
    await session.chooseEngine({ ...met!.engine!, id: "AJ300P", kind: null });
    await when((state) => read3(state) && state.fuelTrimOffer !== null);
    expect(session.getState()).toMatchObject({ stopStartOffer: "NO_CHECK", misfireOffer: "NO_CHECK", gearboxOffer: "NO_CHECK", fuelTrimOffer: "NO_CHECK", chainOffer: "NO_CHECK", adblueOffer: "NO_CHECK" });
  });
});

describe("what the cable says of a car's battery", () => {
  it("is no car at once before a battery was seen", () => {
    expect(supplyAfter(null, 0, "NO_BATTERY")).toEqual({ supply: "none", lows: 1 });
  });

  it("keeps a battery through a dip, as when the engine starts, and loses it only after readings running", () => {
    let now = supplyAfter(null, 0, "MEASURED");
    expect(now).toEqual({ supply: "battery", lows: 0 });
    now = supplyAfter(now.supply, now.lows, "NO_BATTERY");
    expect(now.supply).toBe("battery");
    now = supplyAfter(now.supply, now.lows, "MEASURED");
    expect(now).toEqual({ supply: "battery", lows: 0 });
    for (let one = 1; one < BATTERY_GONE_AFTER; one += 1) now = supplyAfter(now.supply, now.lows, "NO_BATTERY");
    expect(now.supply).toBe("battery");
    now = supplyAfter(now.supply, now.lows, "NO_BATTERY");
    expect(now.supply).toBe("none");
  });

  it("is not known on a cable that does not measure, and a busy cable changes nothing", () => {
    expect(supplyAfter(null, 0, "OFF_SCALE")).toEqual({ supply: null, lows: 0 });
    expect(supplyAfter("battery", 1, "BUSY")).toEqual({ supply: "battery", lows: 1 });
  });
});

describe("a kept session", () => {
  it("counts a block that answered without its codes among those that answered, and compares none of its codes (2026-12-22)", () => {
    const x = keptSession({
      startedUnixMs: 1,
      car: null,
      answered: ["ABS"],
      silent: ["PCM"],
      untold: ["IPC"],
      behindGateway: [],
      notRead: [],
      codes: [],
      cleared: [],
      unansweredClears: [],
      checkMillivolts: null,
      runningMillivolts: null,
      mileage: [],
      gateways: [],
      liveRead: false,
      mayBeGateway: [],
      stopStart: null, misfire: null, gearbox: null, gears: null, fuelTrim: null, adblue: null, timingChain: null, crashRecords: null, alarmMemory: null, terrainModes: null,
      writtenBy: null,
    });
    expect(x.answered).toBe(2);
    expect([...(x.heard ?? [])]).toEqual(["ABS"]);
  });

  it("says of a session in which no block gave its codes just that, and not that there are none (2027-01-01)", () => {
    const row = (answered: string[], untold: string[], silent: string[]) => sessResult(keptSession(keptOf(new Date(0), null, "MY10", [], { answered, untold, silent })));
    const was = language();
    setLanguage("uk");
    const rows = [row([], [], ["PCM"]), row([], ["IPC"], ["PCM"]), row(["ABS"], [], ["PCM"])];
    setLanguage(was);
    expect(rows).toEqual(["жоден блок не відповів", "жоден блок не дав своїх кодів", "кодів немає у 1 блоці"]);
  });

  it("does nothing with a confirmation given before the car on the cable changed (2026-12-22)", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    begin(car);
    await when(read3);
    const basis = session.basis();
    car.set({ millivolts: 0 });
    await when((state) => !state.here);
    car.set({ millivolts: 12_600, link: 2, identity: () => named(OTHER, DISCOVERY) });
    await when((state) => state.stage === 3 && state.here && state.named?.vin === OTHER);
    expect(await session.clear(["PCM"], basis)).toBe("another car");
    expect(car.requests.clears).toEqual([]);
  });

  it("asks the car's number again after one reading without a battery, and does nothing to another car on the word given for the first (2026-12-25)", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    begin(car);
    const first = await when(read3);
    const basis = session.basis();
    // The cable went to another car of the same model between two readings that see a battery: one reading under it.
    car.set({ identity: () => named(OTHER, DISCOVERY) });
    dip(car);
    const next = await when((state) => state.stage === 3 && state.here && state.named?.vin === OTHER);
    expect(next.readAt).not.toBe(first.readAt);
    expect(await session.clear(["PCM"], basis)).toBe("another car");
    expect(car.requests.clears).toEqual([]);
  });

  it("begins a check anew where the link to the car moved under it: no check is made of two links (2026-12-25)", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    const { readCodes } = car.core;
    let moved = false;
    car.core.readCodes = (block, context) => {
      if (block === "PCM" && !moved) {
        moved = true;
        car.set({ link: 2 });
      }
      return readCodes(block, context);
    };
    begin(car);
    const state = await when(read3);
    expect([...state.answers].map(([block, answer]) => `${block} ${answer.link}`)).toEqual(["ABS 2", "PCM 2", "RLM 2"]);
    expect(state.here).toBe(true);
  });

  it("checks no model chosen while no battery stands behind the cable (2026-12-22)", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", millivolts: 0 });
    begin(car);
    await when((state) => state.supply === "none" && state.cars.length > 0);
    await session.choose(session.getState().cars[0]);
    expect(reads(car).some((what) => what.startsWith("survey"))).toBe(false);
  });

  it("does not take a car to be on the cable where no block answered its check (2026-12-22)", async () => {
    const car = fake({
      cable: "ADAPTER_DETECTED",
      answers: Object.fromEntries(BLOCKS.map((one) => [one.ecuFamily, silent(one.ecuFamily)])),
    });
    begin(car);
    const state = await when(read3);
    expect(state.here).toBe(false);
  });

  it("reads nothing for an engine chosen once the car has left the cable (2026-12-22)", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    begin(car);
    const first = await when(read3);
    car.set({ millivolts: 0 });
    await when((state) => !state.here);
    const asked = car.asked.length;
    const other = enginesOf(first.named!.car).find((engine) => engine.kind !== first.named?.engine?.kind) ?? null;
    await session.chooseEngine(other!);
    expect(session.getState().named?.engine?.kind).toBe(other?.kind);
    expect(car.asked.slice(asked).filter((what) => /^survey|^codes/.test(what))).toEqual([]);
  });

  it("stops the live values when the car leaves the cable (2026-12-22)", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    begin(car);
    await when(read3);
    await session.openLive();
    await when(() => car.asked.some((what) => what.startsWith("live ")));
    car.set({ millivolts: 0 });
    await when((state) => !state.here);
    await when(() => car.asked.includes("live stop"));
  });

  it("keeps the car's number and year where the same model is chosen again (2026-12-22)", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    begin(car);
    const first = await when(read3);
    expect(first.named).toMatchObject({ vin: VIN, year: 2011 });
    await session.choose(first.named!.car);
    const again = await when((state) => state.stage === 3 && state.readAt !== first.readAt);
    expect(again.named).toMatchObject({ vin: VIN, year: 2011 });
    await session.readHistory();
    expect(car.asked).toContain(`history ${VIN}`);
  });

  it("does nothing with a confirmation given before the same car came back, and clears once its codes are read again (2026-12-22)", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    begin(car);
    await when(read3);
    const basis = session.basis();
    car.set({ millivolts: 0 });
    await when((state) => !state.here);
    car.set({ millivolts: 12_600 });
    await when((state) => state.here);
    expect(await session.clear(["PCM"], basis)).toBe("another car");
    // Confirmed again, on reads over the link before: they are read again first.
    expect(await session.clear(["PCM"], session.basis())).toBe("read again");
    await session.refreshCodes(["PCM"]);
    const done = await session.clear(["PCM"], session.basis());
    expect(Array.isArray(done) ? done.map((one) => one.state) : done).toEqual(["CLEARED"]);
    expect(car.requests.clears.map((one) => one.link)).toEqual([session.getState().link]);
  });

  it("does nothing with a confirmation given before the digital model was put on again (2026-12-22)", async () => {
    const car = fake({ answers: { PCM: read("PCM", { dtcs: [code("P0171-00")] }) } });
    begin(car);
    const { cars } = await when((state) => state.data.state === "ready");
    await session.connectModel(cars.find((one) => one.key === "L319 MY10")!);
    await session.switchIgnition(true);
    await when(read3);
    const basis = session.basis();
    await session.switchIgnition(false);
    await session.switchIgnition(true);
    await when(read3);
    expect(await session.clear(["PCM"], basis)).toBe("another car");
    expect(car.requests.clears).toEqual([]);
  });

  it("checks a model chosen on a cable that does not measure its voltage (2026-12-22)", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", identity: () => named(null, null), voltageState: "UNSUPPORTED" });
    begin(car);
    await when((state) => state.stage === 1 && state.naming === "silent");
    await session.choose(session.getState().cars.find((one) => one.key === "L319 MY10")!);
    await engineOf("306DT");
    await when(read3);
    expect(reads(car)).toContain("codes PCM");
    expect(session.getState().supply).toBeNull();
  });

  it("keeps the car's number where another model is chosen for it, and knows no year of it (2026-12-22)", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    begin(car);
    const first = await when(read3);
    await session.choose(session.getState().cars.find((one) => one.key === "L319 MY12")!);
    await engineOf("306DT");
    const again = await when((state) => state.stage === 3 && state.readAt !== first.readAt);
    expect(again.named).toMatchObject({ vin: VIN, decoded: null, car: { key: "L319 MY12" } });
    await session.readHistory();
    expect(car.asked).toContain(`history ${VIN}`);
  });
});
