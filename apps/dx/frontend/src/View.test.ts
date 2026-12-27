import { describe, expect, it } from "vitest";
import { carsOf } from "./cars";
import { momentsOf, timesOf } from "./faultTimes";
import { FIRST_STATE, type SessionState } from "./session";
import { BLOCKS, behind, block, broken, code, CONFIGURATION, kept, kilometres, read, silent } from "./test/fake";
import { answerText, faultsOf, linesOf, lowBattery, presenceText, viewOf } from "./view";
import { setLanguage } from "./words";

const [car] = carsOf({
  programmes: [{ program: "L319", markers: [{ marker: "MY10", modelYearFrom: 2010, modelYearTo: 2011 }], powertrains: [], variants: [] }],
});

function state(more: Partial<SessionState> = {}): SessionState {
  return {
    ...FIRST_STATE,
    connected: true,
    stage: 3,
    named: { car, year: 2011, vin: "SALLAAA43BA000000", decoded: null, engine: null, chosen: false },
    order: BLOCKS,
    asked: BLOCKS.length,
    configuration: CONFIGURATION,
    ...more,
  };
}
const statesOf = (more: Partial<SessionState>) =>
  Object.fromEntries((viewOf(state(more))?.blocks ?? []).map((one) => [one.id, one.state]));
const verdict = (ecuFamily: string, is: "FITTED" | "NOT_FITTED") => ({ ecuFamily, verdict: is, causes: [] });

describe("the state of a block", () => {
  it("is what it answered, and silence means what the car's equipment makes of it", () => {
    const order = ["A", "B", "C", "D", "E", "F", "G", "H", "I"].map((id) =>
      block(id, { fitment: ["A", "B", "C", "H"].includes(id) ? "mandatory" : "optional" }),
    );
    const configuration = {
      ...CONFIGURATION,
      presence: [verdict("D", "FITTED"), verdict("E", "NOT_FITTED"), verdict("G", "NOT_FITTED")],
    };
    const answers = new Map([
      ["A", read("A")],
      ["B", read("B", { dtcs: [code("P0171-00")] })],
      ["C", silent("C")],
      ["D", silent("D")],
      ["E", silent("E")],
      ["F", silent("F")],
      ["G", read("G")],
      ["H", read("H", { negativeResponse: "ServiceNotSupported" })],
      ["I", broken("I")],
    ]);
    expect(statesOf({ order, configuration, answers })).toEqual({
      A: "ok",
      B: "codes",
      C: "must",
      D: "in",
      E: "out",
      F: "unk",
      G: "okout",
      H: "mute",
      I: "fail",
    });
  });

  it("is not a silence where nothing was asked", () => {
    const answers = new Map([["ABS", read("ABS")], ["PCM", read("PCM")], ["RLM", read("RLM")]]);
    expect(statesOf({ answers })).toEqual({ TEL: "gate", ABS: "ok", PCM: "ok", RLM: "ok", VIM: "notread" });
    setLanguage("uk");
    const view = viewOf(state({ answers }));
    expect(answerText(view!.blocks[4])).toBe("поки не читаємо: спершу будиться через BCM");
    // The engine is chosen before a block is asked: nobody is sent to choose it again.
    const twofold = block("ESP", { applicability: "INSUFFICIENT_CONTEXT", dtcRead: { status: "NOT_APPLICABLE", reasons: [] } });
    expect(answerText(viewOf(state({ order: [twofold] }))!.blocks[0])).toBe("поки не читаємо: дані не кажуть, яка його адреса на цьому авто");
    expect(statesOf({ answers: new Map(), stage: 2, asked: 1, now: { block: "ABS", since: 0 } })).toEqual({
      TEL: "gate",
      ABS: "now",
      PCM: "pending",
      RLM: "pending",
      VIM: "pending",
    });
  });

  it("behind a gateway is what the gateway brought", () => {
    const of = (outcome: Parameters<typeof behind>[1], dtcs = [] as ReturnType<typeof code>[]) =>
      statesOf({ behind: new Map([["TEL", behind("TEL", outcome, dtcs)]]) }).TEL;
    expect(of("ANSWERED")).toBe("ok");
    expect(of("ANSWERED", [code("B1A11-13")])).toBe("codes");
    expect(of("NOT_LISTED")).toBe("unseen");
    expect(of("GATEWAY_SILENT")).toBe("gate");
    expect(of("SILENT")).toBe("unk");
  });

  it("says the whole line where the whole line is silent", () => {
    const answers = new Map([["ABS", silent("ABS")], ["PCM", silent("PCM")], ["RLM", silent("RLM")]]);
    const quiet = [{ route: "hs-can", asked: 3, heard: null }];
    expect(statesOf({ answers, quiet })).toMatchObject({ ABS: "bus", PCM: "bus", RLM: "bus" });
    expect(statesOf({ answers })).toMatchObject({ ABS: "must", PCM: "must", RLM: "unk" });
  });

  it("does not call a block fitted or missing where the configuration did not say", () => {
    setLanguage("uk");
    const [, abs, , rlm] = viewOf(state({}))!.blocks;
    expect(presenceText(abs, true)).toBe("обов’язковий");
    expect(presenceText(rlm, true)).toBe("не визначено");
    expect(presenceText(rlm, false)).toBe("не визначено — конфігурацію не прочитано");
  });
});

describe("a code", () => {
  it("is active, stored or history by its status, and a K-line block says only whether it is there", () => {
    const states = faultsOf("PCM", [code("P0100-00", "0B"), code("P0101-00", "08"), code("P0102-00", "50"), code("P0103-00", "00", { present: true }), code("P0104-00", "09", { present: false })]).map((one) => one.state);
    expect(states).toEqual(["active", "stored", "historic", "active", "stored"]);
  });

  it("is said in our words for the block they were written for, else in the data's", () => {
    setLanguage("uk");
    const [ours, data, english] = [
      faultsOf("PCM", [code("P0171-00")])[0].text,
      faultsOf("BCM", [code("P0171-00", "09", { descriptionTexts: { ukr: "Надто бідна суміш" } })])[0].text,
      faultsOf("BCM", [code("B13D8-11")])[0].text,
    ];
    expect(ours).not.toBe("P0171-00 in English");
    expect(data).toBe("Надто бідна суміш");
    expect(english).toBe("B13D8-11 in English");
    setLanguage("en");
    expect(faultsOf("BCM", [code("P0171-00", "09", { descriptionTexts: { ukr: "Надто бідна суміш" } })])[0].text).toBe("P0171-00 in English");
  });
});

describe("when a code was set (2026-12-26)", () => {
  it("is one moment only where the block wrote down one: what came again within a kilometre is two", () => {
    setLanguage("uk");
    const volts = (value: string) => [{ name: "Supply voltage", nameTexts: {}, raw: 1, value, unit: "V", state: null, note: null }];
    const one = kept("PCM", "P0171-00", 34, 34);
    const again = { ...one, last: { ...one.last!, readings: volts("9.50") } };
    expect(momentsOf(one, {}).columns).toEqual(["Вперше і востаннє"]);
    expect(momentsOf(again, {})).toMatchObject({ columns: ["Вперше", "Востаннє"], rows: [{ label: "Пробіг" }, { values: [{ main: "—" }, { main: "9,50 В" }] }] });
    // In the report they stand at one place either way.
    expect(faultsOf("PCM", [code("P0171-00")], [again]).flatMap(timesOf)).toEqual(["150 100 км"]);
  });

  it("is said of the code it was kept with, and of no other of the block", () => {
    const [set, other] = faultsOf("PCM", [code("P0171-00"), code("P0171-13")], [kept("PCM", "P0171-13", 34, 34), kept("ABS", "P0171-00", 1, 1)]);
    expect(set.kept).toBeNull();
    expect(other.kept?.failureType).toBe("13");
  });
});

describe("the kilometres", () => {
  it("are the number most blocks hold, and how many do", () => {
    const mileage = kilometres({ ABS: 150_134, PCM: 150_134, RLM: 151_000 });
    expect(viewOf(state({ mileage }))?.mileage).toEqual({ value: 150_134, unit: "km", same: 2 });
    expect(viewOf(state({}))?.mileage).toBeNull();
  });
});

describe("a low battery", () => {
  it("is two readings in a row, not the one an engine's start pulls down, and goes a tenth above the edge", () => {
    expect(lowBattery([12_600, 9_900, 12_400])).toBeNull();
    expect(lowBattery([12_600, 11_500, 11_300])).toBe(11.3);
    expect(lowBattery([11_500, 11_300, 11_600])).toBe(11.3);
    expect(lowBattery([11_500, 11_300, 11_700])).toBeNull();
    expect(lowBattery([])).toBeNull();
  });
});

describe("the drawing of the network", () => {
  it("has the lines the cable reaches first, and what stands behind a gateway after them", () => {
    const lines = (ids: string[]) => linesOf((viewOf(state({ order: ids.map((line) => block(line, { logicalNetwork: line })) })))?.blocks ?? []);
    expect(lines(["SUB_MOST", "CAN_MS", "CAN_HS"])).toEqual(["CAN_HS", "CAN_MS", "SUB_MOST"]);
    expect(lines(["SUB_MOST", "SUB_CAN1", "BO_MSCAN", "CH_HSCAN", "PT_HSCAN"])).toEqual(["PT_HSCAN", "CH_HSCAN", "BO_MSCAN", "SUB_CAN1", "SUB_MOST"]);
  });
});
