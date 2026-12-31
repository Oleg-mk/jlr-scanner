import { afterEach, describe, expect, it } from "vitest";
import type { ReadableIdentifierSummary } from "./contracts.generated";
import { missingText, offersOf, onTiles, opening, parameterName, titlesOf, valueText } from "./liveView";
import { block, GENERAL } from "./test/fake";
import { setLanguage } from "./words";

afterEach(() => setLanguage("uk"));

const summary = (identifier: string, names: string[], more: Partial<ReadableIdentifierSummary> = {}): ReadableIdentifierSummary => ({
  identifier,
  parameters: names,
  ...more,
});

describe("what a block offers", () => {
  it("is each parameter once, with its unit, and not what says what the block is", () => {
    const offers = offersOf("PCM", [
      summary("0x1E1C", ["Engine control module voltage", "Engine control module voltage"], { units: ["V", "V"] }),
      summary("0xF111", ["Part number"], { passport: true }),
      summary("0xDE01", ["Ambient air temperature"], { units: [""], parameterTexts: { rus: ["Температура воздуха"] } }),
    ]);
    expect(offers.map((offer) => [offer.key, offer.unit])).toEqual([
      ["PCM|0x1E1C|Engine control module voltage", "V"],
      ["PCM|0xDE01|Ambient air temperature", null],
    ]);
    expect(offers[1].texts).toEqual({ rus: "Температура воздуха" });
  });

  it("opens on what SDD names for the car, else the standard one, never one named for the block type alone", () => {
    const pcm = block("PCM", {
      readableIdentifiers: [
        summary("0x1234", ["Engine speed"], { qualification: "vehicle", units: ["rpm"] }),
        summary("0x2345", ["Vehicle speed"], { qualification: "module", units: ["kph"] }),
      ],
    });
    const live = opening("X250 MY13", [block("ABS"), pcm], GENERAL);
    expect(live.dial).toEqual({ rpm: "PCM|0x1234|Engine speed", speed: "PCM|0xF40D|Vehicle speed" });
    expect(live.tiles).toEqual(["PCM|0xF405|Engine coolant temperature", "PCM|0xF404|Calculated load value"]);
    expect(live.set).toHaveLength(4);
    expect(live.first).toBe("PCM");
    // A car without an engine block opens on the first block that has something, with nothing chosen.
    const plain = opening("X250 MY13", [block("BCM", { readableIdentifiers: [summary("0x0301", ["Ambient air temperature"])] })], GENERAL);
    expect(plain.set).toEqual([]);
    expect(plain.first).toBe("BCM");
  });
});

describe("the words of a parameter", () => {
  it("are the owner's: no module, ECU or DTC, in each language", () => {
    expect(parameterName("x", {}, { ukr: { x: "Напруга модуля керування" } })).toBe("Напруга блока керування");
    expect(parameterName("x", {}, { ukr: { x: "Стан модулі" } })).toBe("Стан блоці");
    // A name our table lacks is SDD's English, in the same words.
    expect(parameterName("ECU temperature", {}, {})).toBe("Module temperature");
    setLanguage("en");
    expect(parameterName("Number of DTCs", {}, {})).toBe("Number of fault codes");
    expect(parameterName("Main engine control module voltage supply", {}, {})).toBe("Control module supply voltage");
    setLanguage("ru");
    expect(parameterName("x", { rus: "Напряжение в модуле" }, {})).toBe("Напряжение в блоке");
    expect(parameterName("x", {}, { rus: { x: "RPM двигателя" } })).toBe("обороты двигателя");
  });

  it("say a block's number or its block where two alike stand together, and nothing where one stands alone", () => {
    const words = (key: string) => (key.endsWith("speed") ? "Оберти" : "Інше");
    expect(titlesOf(["PCM|0xF40C|Engine speed", "PCM|0x1234|Engine speed", "PCM|0x0301|Other"], true, words)).toEqual({
      "PCM|0xF40C|Engine speed": "Оберти · номер F40C",
      "PCM|0x1234|Engine speed": "Оберти · номер 1234",
      "PCM|0x0301|Other": "Інше",
    });
    expect(titlesOf(["PCM|0xF40C|Engine speed", "TCM|0xF40C|Engine speed"], true, words)).toEqual({
      "PCM|0xF40C|Engine speed": "Оберти · PCM",
      "TCM|0xF40C|Engine speed": "Оберти · TCM",
    });
  });

  it("leave out on a tile the words that several of them begin with alike, and keep them where one alone does", () => {
    const told = (...titles: string[]) => Object.values(onTiles(titles, Object.fromEntries(titles.map((title) => [title, title]))));
    expect(told("Робочі цикли — сигнал бака — Рівень 1", "Робочі цикли — сигнал бака — Рівень 2", "Напруга")).toEqual([
      "Сигнал бака — Рівень 1",
      "Сигнал бака — Рівень 2",
      "Напруга",
    ]);
    expect(told("Робочі цикли — сигнал бака — Рівень 1", "Робочі цикли — Стан")).toEqual(["Робочі цикли — сигнал бака — Рівень 1", "Робочі цикли — Стан"]);
  });
});

describe("a reading", () => {
  const value = (text: string | null, unit: string | null, state: string | null = null) => ({
    ecuFamily: "PCM",
    identifier: "0xF405",
    name: "Engine coolant temperature",
    value: text,
    unit,
    state,
    note: null,
    raw: null,
    minimum: null,
    maximum: null,
    samples: 1,
    atMs: 0,
  });

  it("is written with its converter's decimals and its unit, a state in words", () => {
    expect(valueText(value("89.5", "degC"))).toBe("89,5 °C");
    expect(valueText(value("150134", "km"))).toBe("150 134 км");
    // The units the data have since pressures and heights are told right (ADR-0061).
    expect(valueText(value("101", "kPa"))).toBe("101 кПа");
    expect(valueText(value("-12", "mm"))).toBe("−12 мм");
    expect(valueText(value("4", "N"))).toBe("4 Н");
    expect(valueText(value("1", "int", "On"))).toBe("увімкнено");
    expect(valueText(null)).toBe("—");
    setLanguage("en");
    expect(valueText(value("2.500", "V"))).toBe("2.500 V");
  });

  it("says why there is none: the block has no such parameter, or it does not answer", () => {
    const entry = { ecuFamily: "PCM", identifier: "0xF40C", routeId: "", routeValidation: "", reads: 0, failures: 3, lastResponseHex: null };
    expect(missingText({ ...entry, dropped: true, reason: "", negativeResponse: "RequestOutOfRange" })).toBe("немає в блоці");
    expect(missingText({ ...entry, dropped: true, reason: "", negativeResponse: null })).toBe("не відповідає");
    expect(missingText({ ...entry, dropped: false, reason: null, negativeResponse: null })).toBeNull();
  });
});
