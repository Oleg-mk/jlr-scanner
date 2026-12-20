import { describe, expect, it } from "vitest";
import { engineImageUrl } from "./engineArt";
import source from "./engineArt.ts?raw";

const pictures = Object.keys(import.meta.glob("../public/engines/*.webp")).map((path) =>
  path.replace(/^.*\/|\.webp$/g, ""),
);
const decoded = (value: string) => [{ name: "Engine", value }];

describe("the picture of the chosen engine", () => {
  it("is the engine SDD's word stands for on that car", () => {
    expect(engineImageUrl("X250", "MY10", "V6DIESEL")).toBe("/engines/306DT.webp");
    expect(engineImageUrl("X152", "MY14", "V8SC")).toBe("/engines/AJ133SC.webp");
    expect(engineImageUrl("L405", "MY13", "V8DIESEL")).toBe("/engines/448DT.webp");
    expect(engineImageUrl("L319", "MY05", "V6DIESEL")).toBe("/engines/276DT.webp");
  });

  it("finds a half year whichever way SDD writes it", () => {
    expect(engineImageUrl("X350", "MY02_5", "V8SC")).toBe("/engines/AJV8-42SC.webp");
    expect(engineImageUrl("X202", "MY02.5", "V8SC")).toBe("/engines/AJV8-42SC.webp");
    expect(engineImageUrl("X202", "MY02_5", "V8SC")).toBe("/engines/AJV8-42SC.webp");
  });

  it("waits where the word stands for two engines, until the variant or the VIN says the litres", () => {
    expect(engineImageUrl("L319", "MY12", "V6DIESEL")).toBeNull();
    expect(engineImageUrl("L319", "MY12", "V6DIESEL", "3L")).toBe("/engines/306DT.webp");
    expect(engineImageUrl("L319", "MY12", "V6DIESEL", "2.7L")).toBe("/engines/276DT.webp");
    expect(engineImageUrl("X250", "MY10", "V8NA", null, decoded("5.0L V8"))).toBe("/engines/AJ133.webp");
    expect(engineImageUrl("X250", "MY10", "V8NA", null, decoded("4,2 л V8"))).toBe("/engines/AJV8-42.webp");
    expect(engineImageUrl("X250", "MY10", "V8NA", null, decoded("V8"))).toBeNull();
  });

  it("is none for litres the car's years do not have", () => {
    expect(engineImageUrl("X250", "MY08", "V8NA", "4.2L")).toBe("/engines/AJV8-42.webp");
    expect(engineImageUrl("X250", "MY08", "V8NA", "5L")).toBeNull();
  });

  it("is none for what is not known", () => {
    expect(engineImageUrl("X250", null, "V6DIESEL")).toBeNull();
    expect(engineImageUrl("X250", "MY10", null)).toBeNull();
    expect(engineImageUrl("X999", "MY10", "V6DIESEL")).toBeNull();
    expect(engineImageUrl("X400", "MY04", "AJ61")).toBeNull();
  });

  it("has every picture the table names, and no other", () => {
    const named = [...source.matchAll(/\["([^"]+)", \d\.\d\]/g)].map(([, picture]) => picture);
    expect([...new Set(named)].sort()).toEqual([...pictures].sort());
  });
});
