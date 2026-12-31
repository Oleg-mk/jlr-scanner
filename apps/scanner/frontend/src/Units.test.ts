import { afterEach, describe, expect, it } from "vitest";
import { setCurrentLanguage } from "./i18n";
import { unitLabel, withUnit } from "./units";

/**
 * The library carries SDD's unit codes; the screen shows symbols in the
 * interface language. `int` is SDD's word for "no unit" and shows nothing,
 * and a code the table does not know is shown as it is (2026-09-17).
 */
describe("units", () => {
  afterEach(() => setCurrentLanguage("en"));

  it("turns SDD's codes into symbols", () => {
    expect(unitLabel("degC")).toBe("°C");
    expect(unitLabel("pct")).toBe("%");
    expect(unitLabel("kph")).toBe("km/h");
    expect(unitLabel("uA")).toBe("µA");
    expect(unitLabel("kPa")).toBe("kPa");
    expect(unitLabel("R")).toBe("Ω");
    expect(unitLabel("m/s^2")).toBe("m/s²");
  });

  it("writes the symbol in the interface language", () => {
    setCurrentLanguage("uk");
    expect(withUnit("13,6", "V")).toBe("13,6 В");
    expect(withUnit("60", "kph")).toBe("60 км/год");
    expect(withUnit("812", "rpm")).toBe("812 об/хв");
    // The units the data have since pressures and heights are told right (ADR-0061).
    expect(withUnit("101", "kPa")).toBe("101 кПа");
    expect(withUnit("0.6", "ms")).toBe("0.6 мс");
    expect(withUnit("-12", "mm")).toBe("-12 мм");
    expect(withUnit("4", "N")).toBe("4 Н");
    setCurrentLanguage("ru");
    expect(withUnit("60", "kph")).toBe("60 км/ч");
    expect(withUnit("812", "rpm")).toBe("812 об/мин");
    expect(withUnit("21", "degC")).toBe("21 °C");
  });

  /**
   * The two units the core gives a battery value by JLR's own description of
   * it (ADR-0030, amended 2026-12-15). Days are a word, and a word takes its
   * form from the number; a counter in multiples of 90 A·h reads as the
   * product it is, with the number SDD shows left as SDD shows it.
   */
  it("says days in the form the number asks for, and a multiple of 90 A·h as a product", () => {
    expect(withUnit("1287", "Day")).toBe("1287 days");
    expect(withUnit("1", "Day")).toBe("1 day");
    expect(withUnit("41.3", "x90Ah")).toBe("41.3 × 90 A·h");
    setCurrentLanguage("uk");
    expect(withUnit("1", "Day")).toBe("1 день");
    expect(withUnit("1283", "Day")).toBe("1283 дні");
    expect(withUnit("1287", "Day")).toBe("1287 днів");
    expect(withUnit("1212", "Day")).toBe("1212 днів");
    expect(withUnit("0", "Day")).toBe("0 днів");
    expect(withUnit("41.3", "x90Ah")).toBe("41.3 × 90 А·год");
    setCurrentLanguage("ru");
    expect(withUnit("1281", "Day")).toBe("1281 день");
    expect(withUnit("1283", "Day")).toBe("1283 дня");
    expect(withUnit("1287", "Day")).toBe("1287 дней");
    expect(withUnit("41.3", "x90Ah")).toBe("41.3 × 90 А·ч");
    // Where the unit stands alone, over a chart, it has no number to follow.
    expect(unitLabel("Day")).toBe("дней");
  });

  it("shows nothing for int, for no unit, and a code it does not know as it is", () => {
    expect(unitLabel("int")).toBe("");
    expect(withUnit("7", "int")).toBe("7");
    expect(withUnit("7", null)).toBe("7");
    expect(unitLabel("furlong")).toBe("furlong");
    expect(withUnit("3", "furlong")).toBe("3 furlong");
  });
});
