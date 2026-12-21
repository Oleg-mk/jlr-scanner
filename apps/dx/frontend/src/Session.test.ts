import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { enginesOf } from "./engines";
import { CarSession, type Pace, type SessionState } from "./session";
import { BLOCKS, block, code, CONFIGURATION, DISCOVERY, fake, gone, named, read, silent, VIN, type Fake } from "./test/fake";

const QUICK: Pace = { watch: 5, follow: 1, askAgain: 5, askFor: 60, volts: 5 };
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
const reads = (car: Fake) => car.asked.filter((what) => !["look", "data", "cars"].includes(what));

beforeEach(() => window.localStorage.clear());
afterEach(() => session.stop());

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
      "mileage",
      // Of the blocks that answered, the one the data say keeps the battery's values.
      "battery PCM",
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
    expect(session.getState()).toMatchObject({ stage: 3, named: { vin: "SALZZZZZZZZ000000", car: { key: "L319 MY12" } } });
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
  it("chosen by the person opens what waited for it, and asks nobody twice", async () => {
    const waiting = block("PCM", {
      applicability: "INSUFFICIENT_CONTEXT",
      requestId: null,
      dtcRead: { status: "NOT_APPLICABLE", reasons: ["the vehicle description lacks a detail"] },
    });
    const identity = named(VIN, { ...DISCOVERY, powertrain: null });
    const car = fake({
      cable: "ADAPTER_DETECTED",
      identity: () => ({ ...identity, decoded: { ...identity.decoded!, attributes: [], suggestedPowertrain: null } }),
      blocks: [block("ABS"), waiting],
      // A copy in another block answers, and decides nothing.
      configuration: { ...CONFIGURATION, reads: CONFIGURATION.reads.map((one) => ({ ...one, ecuFamily: "IPC", role: "copy" })) },
    });
    begin(car);
    const state = await when(read3);
    expect(state.named?.engine).toBeNull();
    expect(car.asked).not.toContain("codes PCM");
    // The configuration is kept by a block that waited too: it is read now, and once.
    car.set({ blocks: [block("ABS"), block("PCM")], configuration: CONFIGURATION });
    const diesel = enginesOf(state.named!.car).find((one) => one.id === "306DT")!;
    await session.chooseEngine(diesel);
    expect(car.asked).toContain("survey L319 MY10 V6DIESEL 3L");
    expect(car.asked.filter((what) => what.startsWith("codes"))).toEqual(["codes ABS", "codes PCM"]);
    expect(car.asked.filter((what) => what === "configuration")).toHaveLength(2);
    expect(session.getState()).toMatchObject({ stage: 3, named: { engine: { id: "306DT" }, chosen: true } });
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
    const results = await session.clear(["PCM"]);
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
    await expect(session.clear(["PCM"])).rejects.toThrow("the cable went");
    expect(car.asked.filter((what) => what.startsWith("consent")).slice(-2)).toEqual(["consent on", "consent off"]);
  });

  it("keeps the codes of a block that refused", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", clear: () => ({ state: "REFUSED", codesAfter: null, refusal: "ConditionsNotCorrect" }) });
    begin(car);
    await when(read3);
    await session.clear(["PCM"]);
    expect(session.getState().answers.get("PCM")?.dtcs).toHaveLength(1);
    expect(session.getState().cleared.size).toBe(0);
  });

  it("reads the blocks behind a gateway under the same consent", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    begin(car);
    await when(read3);
    await session.readBehindGateway("SUB_MOST");
    const from = car.asked.indexOf("consent on");
    expect(car.asked.slice(from).filter((what) => what !== "look")).toEqual(["consent on", "behind SUB_MOST", "behind?", "consent off", "keep"]);
    expect(session.getState().behind.get("TEL")?.outcome).toBe("ANSWERED");
    expect(session.getState().gateway).toBeNull();
  });
});

describe("the digital model", () => {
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

  it("is the car that was chosen also where the car cannot name itself", async () => {
    const car = fake({ identity: () => named(null, null) });
    begin(car);
    const { cars } = await when((state) => state.data.state === "ready");
    await session.connectModel(cars[0]);
    await session.switchIgnition(true);
    expect(session.getState()).toMatchObject({ stage: 3, named: { vin: null, car: { key: "L319 MY05", model: "Discovery 3" } } });
  });
});
