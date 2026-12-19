import { t } from "./i18n";
import type { RoutineOccasion, RoutineStep } from "./routineRun";

/**
 * What SDD does around a reset, in this product's words (ADR-0036, the third
 * amendment of 2026-12-19): the screen SDD shows before it says when the
 * reset is needed, and its menu has the ignition, the gear and the codes
 * seen to before the reset and after it. The application says the same to
 * the person at the car, who does it; it does not claim to have seen it done.
 */

/** When SDD says a reset is needed. */
export function occasionSentence(occasion: RoutineOccasion): string {
  switch (occasion) {
    case "OIL_CHANGED":
      return t("After the engine oil has been changed.");
    case "GEARBOX_OIL_CHANGED":
      return t("After the gearbox oil has been changed, or when the gearbox was replaced and its control module kept.");
    case "PARTICULATE_FILTER_REPLACED":
      return t("Only when the particulate filter has been replaced: reset without a new one, the old filter can overfill and be damaged.");
    case "FILTER_PRESSURE_SENSOR_REPLACED":
      return t("When the particulate filter's differential pressure sensor has been replaced.");
    case "INJECTION_PARTS_REPLACED":
      return t("When the air mass meter or another part of the fuel injection has been replaced.");
    case "WATER_DRAINED":
      return t("After the water has been drained from the fuel system by hand.");
    case "SHORT_CIRCUIT_MENDED":
      return t("After the short circuit this module's code points to has been found and repaired: while one remains, the routine does not complete.");
    case "HEADLAMP_WARNING_LIT":
      return t("When the warning lamp of the adaptive headlamps is lit.");
    case "BRAKE_DISCS_REPLACED":
      return t("Only when all the brake discs have been replaced.");
    case "BATTERY_REPLACED":
      return t("Only when a new vehicle battery has been fitted.");
    case "REFRIGERANT_CIRCUIT_OPENED":
      return t("When the refrigerant circuit of the air conditioning has been opened.");
    case "AIR_CONDITIONING_SERVICED":
      return t("When the air conditioning unit has been replaced or the system recharged, and every other fault has been repaired.");
    case "HIGH_PRESSURE_PUMP_REPLACED":
      return t("When the high-pressure fuel pump has been replaced, and every other fault has been repaired.");
  }
}

/**
 * SDD's steps as things to do, one sentence each. A module answers only with
 * the ignition on, and SDD's clearing of the codes switches it on again by
 * itself where the step before put it off: here that is said. SDD looks at
 * the gear once more after the reset; a selector that was put in Park before
 * it (`parked`) is left there.
 */
export function stepSentences(steps: readonly RoutineStep[], parked = false): string[] {
  let off = false;
  return steps.map((step) => {
    const again = off;
    if (step !== "WAIT_TEN_SECONDS") off = step === "IGNITION_OFF";
    switch (step) {
      case "IGNITION_ON":
        return again ? t("Switch the ignition on again.") : t("Switch the ignition on, the engine not running.");
      case "IGNITION_OFF":
        return t("Switch the ignition off.");
      case "GEAR_PARK":
        return parked ? t("Leave the gear selector in Park.") : t("The gear selector in Park.");
      case "WAIT_TEN_SECONDS":
        return t("Wait 10 seconds.");
      case "CLEAR_CODES":
        return again
          ? t("Switch the ignition on again and clear the fault codes of this module.")
          : t("Clear the fault codes of this module.");
      case "READ_CODES":
        return again
          ? t("Switch the ignition on again and read the fault codes of this module: one that has come back is present.")
          : t("Read the fault codes of this module: one that has come back is present.");
    }
  });
}
