import { describe, expect, it } from "vitest";
import { carsOf, type Car } from "./cars";
import type { VinDecodeSnapshot } from "./contracts.generated";
import { engineByNumber, engineInNumber, enginePicture, enginesOf, variantOf } from "./engines";
import table from "./engines.json";

const said = (engine: string, suggestedPowertrain: string | null = null): VinDecodeSnapshot => ({
  vin: "",
  valid: true,
  message: "",
  decodeModel: 1,
  candidates: [1],
  program: null,
  modelYear: null,
  attributes: [{ name: "Engine", value: engine }],
  tableVersion: null,
  suggestedPowertrain,
  suggestedVariant: null,
});
const car = (program: string, marker: string, from = 2010): Car =>
  carsOf({ programmes: [{ program, markers: [{ marker, modelYearFrom: from, modelYearTo: null }], powertrains: [], variants: [] }] })[0];

describe("the engine a number names", () => {
  it("is read from the words of SDD's tables, however they write it", () => {
    const of = (words: string) => {
      const { litres, layout, fuel, breath } = engineInNumber(said(words)) ?? {};
      return [litres, layout, fuel, breath].join(" ");
    };
    expect(of("508PN - V8 5.0 NA Petrol")).toBe("5 V8 P NA");
    expect(of("508PS - AJ133 V8 5.0 S/C Petrol")).toBe("5 V8 P SC");
    expect(of("5.0L SC AJ-133")).toBe("5  P SC");
    expect(of("306DT V6 3.0 Diesel Low Power with cDPF")).toBe("3 V6 D ");
    expect(of("2.7L AJd-V6")).toBe("2.7 V6 D ");
    expect(of("2.2 Puma Euro Spec (EU5)")).toBe("2.2  D ");
    // The petrol turbo has the diesel's letters in its name.
    expect(of("204PT - 2.0 GTDi Petrol (High Power)")).toBe("2  P ");
    expect(of("2.0L GTDi (P)")).toBe("2  P ");
    expect(engineInNumber(said("5.0L AJ-133 or AJ126 3.0L SC (P)"))).toBeNull();
    expect(engineInNumber(null)).toBeNull();
  });

  it("settles the engine only where one of the year's is left", () => {
    expect(engineByNumber(car("X250", "MY13", 2013), said("2.0L GTDi (P)", "GTDI"))?.id).toBe("204PT");
    expect(engineByNumber(car("L319", "MY12", 2012), said("306DT - V6 3.0 Diesel", "V6DIESEL"))?.id).toBe("306DT");
    // Two 5.0 V8 in those years, and the words do not say which.
    const sport = car("L320", "MY10");
    expect(enginesOf(sport).filter((engine) => engine.litres === 5)).toHaveLength(2);
    expect(engineByNumber(sport, said("508PS - V8 5.0 Petrol"))).toBeNull();
    expect(engineByNumber(sport, said("508PS - V8 5.0 SC Petrol"))?.breath).toBe("SC");
    // A car of one engine has it whatever the number says; one of several has none until somebody says.
    expect(engineByNumber(car("L316", "MY07", 2007), null)?.id).toBe("PUMA24");
    expect(engineByNumber(sport, null)).toBeNull();
  });

  it("is split by its litres where SDD splits it", () => {
    expect(variantOf(3, ["2.7L", "3L"])).toBe("3L");
    expect(variantOf(2.7, ["2.7L", "3L"])).toBe("2.7L");
    expect(variantOf(5, ["2.7L", "3L"])).toBeNull();
    expect(variantOf(null, ["3L"])).toBeNull();
  });
});

describe("the owner's table of engines", () => {
  it("has a picture for every engine it draws, and no picture for nothing", () => {
    const files = Object.keys(import.meta.glob("../public/engines/*.webp")).map((path) => path.split("/").pop()?.replace(".webp", ""));
    const drawn = new Set(Object.values(table.cars).flatMap((rows) => rows.map((row) => row[1] as string)));
    expect([...drawn].filter((picture) => !files.includes(picture))).toEqual([]);
    expect(Object.keys(table.pictures).sort()).toEqual([...files].sort());
    const [engine] = enginesOf(car("L319", "MY10"));
    expect(enginePicture(engine)).toMatchObject({ url: `/engines/${engine.picture}.webp` });
  });

  it("has the two-litre diesel of the open Evoque, which SDD's modules, menus and tanks are written for", () => {
    expect(enginesOf(car("L538JV", "MY16", 2016)).filter((engine) => engine.fuel === "D")).toMatchObject([{ id: "AJ200D", kind: "I4DIESEL", litres: 2 }]);
  });

  it("names no engine twice for one car", () => {
    for (const [key, rows] of Object.entries(table.cars)) expect(new Set(rows.map((row) => row[0])).size, key).toBe(rows.length);
  });
});
