import { afterEach, describe, expect, it } from "vitest";
import { LANGUAGE_STORAGE_KEY, setCurrentLanguage, t } from "./i18n";
import { occasionSentence, stepSentences } from "./routineSteps";
import type { RoutineOccasion } from "./routineRun";

/**
 * SDD's steps around a reset as sentences (ADR-0036, the third amendment of
 * 2026-12-19): the same list reads as things to do one after another, in
 * whichever language the window speaks.
 */
describe("the steps around a reset", () => {
  afterEach(() => {
    setCurrentLanguage("en");
    window.localStorage.removeItem(LANGUAGE_STORAGE_KEY);
  });

  it("has the ignition back on before the codes are cleared", () => {
    expect(stepSentences(["IGNITION_OFF", "CLEAR_CODES"])).toEqual([
      "Switch the ignition off.",
      "Switch the ignition on again and clear the fault codes of this module.",
    ]);
    // After a reset the selector was put in Park for: SDD looks once more.
    expect(stepSentences(["GEAR_PARK", "CLEAR_CODES"], true)).toEqual([
      "Leave the gear selector in Park.",
      "Clear the fault codes of this module.",
    ]);
    expect(stepSentences(["IGNITION_ON", "GEAR_PARK"])[1]).toBe("The gear selector in Park.");
  });

  it("reads SDD's longest list through, a wait between off and on included", () => {
    expect(
      stepSentences([
        "IGNITION_OFF",
        "IGNITION_ON",
        "CLEAR_CODES",
        "IGNITION_OFF",
        "WAIT_TEN_SECONDS",
        "READ_CODES",
      ]),
    ).toEqual([
      "Switch the ignition off.",
      "Switch the ignition on again.",
      "Clear the fault codes of this module.",
      "Switch the ignition off.",
      "Wait 10 seconds.",
      "Switch the ignition on again and read the fault codes of this module: one that has come back is present.",
    ]);
  });

  it("says every occasion in every language of the window", () => {
    const all: RoutineOccasion[] = [
      "OIL_CHANGED",
      "GEARBOX_OIL_CHANGED",
      "PARTICULATE_FILTER_REPLACED",
      "FILTER_PRESSURE_SENSOR_REPLACED",
      "INJECTION_PARTS_REPLACED",
      "WATER_DRAINED",
      "SHORT_CIRCUIT_MENDED",
      "HEADLAMP_WARNING_LIT",
      "BRAKE_DISCS_REPLACED",
      "BATTERY_REPLACED",
      "REFRIGERANT_CIRCUIT_OPENED",
      "AIR_CONDITIONING_SERVICED",
      "HIGH_PRESSURE_PUMP_REPLACED",
    ];
    const english = all.map(occasionSentence);
    expect(new Set(english).size).toBe(all.length);
    for (const language of ["uk", "ru"] as const) {
      setCurrentLanguage(language);
      const said = all.map(occasionSentence);
      said.forEach((sentence, at) => expect(sentence).not.toBe(english[at]));
      expect(t("What to do now")).not.toBe("What to do now");
      for (const sentence of stepSentences(["IGNITION_ON", "GEAR_PARK", "IGNITION_OFF", "READ_CODES"])) {
        expect(sentence).toMatch(/[а-яіїєґ]/i);
      }
    }
  });
});
