import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { CauseRequest, HeldFaultCode, VehicleContextInput } from "./contracts.generated";
import { recordedCore, unfolded, type Recording } from "./show/recorded";

const CAR: VehicleContextInput = { vehicleProgram: "L319", modelYear: 2014, powertrain: "V6SC", variant: null, market: null, yearBreakpoint: "MY14" };
const held = (ecuFamily: string, code: string): HeldFaultCode => ({ ecuFamily, code, status: 9 });
const read = (ecuFamily: string, ...codes: string[]) => ({ state: "SUCCEEDED", ecuFamily, dtcs: codes.map((code) => ({ code, failureType: "00" })), link: 1 });
const words = (eng: string) => ({ eng, rus: eng, ukr: eng });
const advice = (kind: string, turn: string, title: string, ...codes: number[]) => ({ kind, turn, title: words(title), number: null, codes, procedure: null, selfTest: null, page: null, protected: false });
const causes = (codes: number[], ...list: unknown[]) => ({ codes, advice: list, notDone: [], waitingForEngine: 0, byConfiguration: false });
const moment = (ms: number, state: string, asked: number) => [ms, { state, asked }] as const;

/** Nobody's car: two blocks, a well model and one that is not, each thing once. */
const RECORDING: Recording = {
  stories: {
    0: {
      "codes PCM": [[10, read("PCM")]],
      "codes ABS": [[10, read("ABS")]],
      voltage: [[10, { state: "MEASURED", millivolts: 14_000 }]],
      "voltage low": [[10, { state: "MEASURED", millivolts: 11_200 }]],
      mileage: [moment(0, "RUNNING", 1), moment(400, "RUNNING", 2), moment(900, "FINISHED", 3)],
      misfire: [moment(0, "RUNNING", 1), moment(500, "RUNNING", 2)],
      complaints: [[10, { groups: [{ title: words("Engine"), complaints: [{ id: "7", phrase: words("Warm"), codes: [], byCode: false }] }] }]],
      "causes 7": [[10, causes([], advice("GUIDE", "NEXT", "a guide"))]],
      "causes 8": [[10, causes([], advice("GUIDE", "GENERAL", "a guide"), advice("CHECK", "GENERAL", "a check"))]],
      faultCauses: [[10, { codes: [] }]],
      connect: [[10, { state: "CONNECTED" }]],
      "clear PCM": [[10, { state: "CLEARED", codesAfter: [] }]],
    },
    3: {
      "codes PCM": [[10, read("PCM", "P0117")]],
      "codes ABS": [[10, read("ABS", "C0040")]],
      held: [[0, [held("ABS", "C0040-00"), held("PCM", "P0117-00")]]],
      records: [[0, { state: "FINISHED", codes: [{ ecuFamily: "ABS", code: "C0040", failureType: "00" }, { ecuFamily: "PCM", code: "P0117", failureType: "00" }] }]],
      complaints: [[10, { groups: [{ title: words("Engine"), complaints: [{ id: "7", phrase: words("Warm"), codes: [1], byCode: true }] }] }]],
      "causes 7": [[10, causes([1], advice("CHECK", "FIRST", "a check", 1), advice("GUIDE", "NEXT", "a guide"))]],
      faultCauses: [[10, { codes: [[words("a wheel sensor")], [words("a wire")]] }]],
    },
  },
  live: {
    "PCM 0xE001": [{ name: "Engine speed", nameTexts: {}, unit: "rpm", note: null, readings: [["700"], ["720"], ["710"]] }],
    "ABS 0xE002": [{ name: "Selector", nameTexts: {}, unit: null, note: null, readings: [["P", "Park"], ["D", "Drive"]] }],
  },
};

/** What is asked is answered once its time has passed. */
const after = async <A,>(asked: Promise<A>, ms = 10): Promise<A> => {
  await vi.advanceTimersByTimeAsync(ms);
  return asked;
};
const request = (codes: HeldFaultCode[], ...complaints: string[]): CauseRequest => ({ context: CAR, vin: null, codes, complaints });

beforeEach(() => void vi.useFakeTimers());
afterEach(() => void vi.useRealTimers());

describe("the core of the show", () => {
  it("answers as the model did with what is wrong with it, and with the well one's where nothing else was written down", async () => {
    const core = recordedCore(RECORDING);
    expect((await after(core.readCodes("PCM", CAR))).dtcs).toEqual([]);
    await after(core.connectModel(3, false, null));
    expect((await after(core.readCodes("PCM", CAR))).dtcs).toMatchObject([{ code: "P0117" }]);
    expect((await after(core.voltage())).millivolts).toBe(14_000);
    await after(core.connectModel(3, true, null));
    expect((await after(core.voltage())).millivolts).toBe(11_200);
    // What was not written down is refused, and not made up.
    await expect(core.readCodes("TCM", CAR)).rejects.toThrow("TCM");
  });

  it("plays a run at the pace it had, holds the last of one that had no end, and ends it where it is stopped", async () => {
    const core = recordedCore(RECORDING);
    expect(await core.startMileage(CAR)).toMatchObject({ state: "RUNNING", asked: 1 });
    await vi.advanceTimersByTimeAsync(500);
    expect(await core.mileage()).toMatchObject({ state: "RUNNING", asked: 2 });
    await vi.advanceTimersByTimeAsync(500);
    expect(await core.mileage()).toMatchObject({ state: "FINISHED", asked: 3 });
    await core.startMisfire(CAR);
    await vi.advanceTimersByTimeAsync(9_000);
    expect(await core.misfire()).toMatchObject({ state: "RUNNING", asked: 2 });
    expect(await core.stopMisfire()).toMatchObject({ state: "FINISHED", verdict: "ENDED", asked: 2 });
    expect(await core.misfire()).toMatchObject({ state: "FINISHED" });
  });

  it("tells on what ground the car was driven as the model did, and another model's own", async () => {
    const ground = { "offer terrain": [[10, "READY"]] as const, terrain: [moment(0, "RUNNING", 0), moment(600, "FINISHED", 12)] };
    const rough = { terrain: [moment(0, "RUNNING", 0), moment(600, "FINISHED", 7)] };
    const core = recordedCore({ ...RECORDING, stories: { 0: { ...RECORDING.stories[0], ...ground }, 3: { ...RECORDING.stories[3], ...rough } } });
    expect(await after(core.terrainOffer({ context: CAR, vin: null }))).toBe("READY");
    expect(await core.startTerrain({ context: CAR, vin: null })).toMatchObject({ state: "RUNNING" });
    await vi.advanceTimersByTimeAsync(700);
    expect(await core.terrain()).toMatchObject({ state: "FINISHED", asked: 12 });
    await after(core.connectModel(3, false, null));
    expect(await after(core.terrainOffer({ context: CAR, vin: null }))).toBe("READY");
    await core.startTerrain({ context: CAR, vin: null });
    await vi.advanceTimersByTimeAsync(700);
    expect(await core.terrain()).toMatchObject({ state: "FINISHED", asked: 7 });
  });

  it("holds no code of a block that was cleared, nor what was kept or may be wrong because of it", async () => {
    const core = recordedCore(RECORDING);
    await after(core.connectModel(3, false, null));
    const both = [held("PCM", "P0117-00"), held("ABS", "C0040-00")];
    // The codes of an answer are told by their places in what was asked, whatever their order was when it was written down.
    expect((await after(core.complaints(request(both)))).groups[0].complaints[0]).toMatchObject({ codes: [0], byCode: true });
    expect((await after(core.causes(request(both, "7")))).advice).toMatchObject([{ turn: "FIRST", codes: [0] }, { turn: "NEXT" }]);
    expect((await after(core.faultCauses({ context: CAR, codes: both }))).codes).toMatchObject([[{ eng: "a wire" }], [{ eng: "a wheel sensor" }]]);
    expect((await core.startRecords(CAR, ["PCM", "ABS"])).codes).toHaveLength(2);

    expect((await after(core.clearCodes("PCM", CAR, 1))).state).toBe("CLEARED");
    expect((await after(core.readCodes("PCM", CAR))).dtcs).toEqual([]);
    const [, left] = both;
    expect((await after(core.complaints(request([left])))).groups[0].complaints[0]).toMatchObject({ codes: [], byCode: false });
    expect((await after(core.causes(request([left], "7")), 20)).advice).toMatchObject([{ kind: "GUIDE", turn: "NEXT" }]);
    expect((await core.startRecords(CAR, ["PCM", "ABS"])).codes).toMatchObject([{ ecuFamily: "ABS" }]);
    // Another trouble, and this one again, is a model put together anew.
    await after(core.connectModel(0, false, null));
    await after(core.connectModel(3, false, null));
    expect((await after(core.readCodes("PCM", CAR))).dtcs).toHaveLength(1);
  });

  it("makes one list of what several complaints lead to: what stands in two of them stands once, at its nearest turn", async () => {
    const core = recordedCore(RECORDING);
    await after(core.connectModel(3, false, null));
    const { codes, advice: list } = await after(core.causes(request([held("PCM", "P0117-00")], "8", "7")));
    expect(codes).toEqual([0]);
    expect(list.map(({ kind, turn }) => `${kind} ${turn}`)).toEqual(["CHECK FIRST", "GUIDE NEXT"]);
  });

  it("sends to every code a complaint is of: a code has no words of its own in the list", async () => {
    const code = (...codes: number[]) => ({ ...advice("CODE", "FIRST", "", ...codes), title: null });
    const core = recordedCore({ ...RECORDING, stories: { ...RECORDING.stories, 3: { ...RECORDING.stories[3], "causes 9": [[10, causes([0, 1], code(0), code(1))]] } } });
    await after(core.connectModel(3, false, null));
    const both = [held("PCM", "P0117-00"), held("ABS", "C0040-00")];
    const { codes, advice: list } = await after(core.causes(request(both, "9")));
    // In the order they were asked with, as the core gives them, and not in the one they were written down in.
    expect(list.map((one) => one.codes)).toEqual([[0], [1]]);
    expect(codes).toEqual([0, 1]);
  });

  it("reads the live values one after another, to the end of what was written down and back", async () => {
    const core = recordedCore(RECORDING);
    const entries = [{ ecuFamily: "PCM", identifier: "0xE001" }, { ecuFamily: "ABS", identifier: "0xE002" }];
    expect((await core.startLive(CAR, entries)).values).toEqual([]);
    await vi.advanceTimersByTimeAsync(130);
    expect((await core.live()).values.map(({ name, value }) => `${name} ${value}`)).toEqual(["Engine speed 700"]);
    // Two of them take 240 ms a round: the fifth reading of the first is the first number again.
    await vi.advanceTimersByTimeAsync(970);
    const { values, roundMs } = await core.live();
    expect(roundMs).toBe(240);
    expect(values[0]).toMatchObject({ value: "700", minimum: 700, maximum: 720, samples: 5 });
    expect(values[0].series?.map(({ value }) => value)).toEqual([700, 720, 710, 720, 700]);
    // What is no number is not drawn.
    expect(values[1]).toMatchObject({ value: "D", state: "Drive", minimum: null, series: [] });
    expect(await core.stopLive()).toMatchObject({ state: "STOPPED", values: [{ value: "700" }, { value: "D" }] });
  });

  it("is unfolded from what was written once, its days brought up to today", () => {
    const night = Date.UTC(2027, 0, 2, 3, 15);
    const packed = { madeUnixMs: night, pool: [{ eng: "a wire" }, [{ $: 0 }, { $: 0 }]], recording: { stories: { 0: { a: [[1, { $: 1 }]], b: [[2, { atUnixMs: night, of: { $: 0 } }]] } }, live: {} } };
    const { stories } = unfolded(packed, night + 3.5 * 86_400_000);
    expect(stories[0].a).toEqual([[1, [{ eng: "a wire" }, { eng: "a wire" }]]]);
    expect(stories[0].b).toEqual([[2, { atUnixMs: night + 3 * 86_400_000, of: { eng: "a wire" } }]]);
  });
});
