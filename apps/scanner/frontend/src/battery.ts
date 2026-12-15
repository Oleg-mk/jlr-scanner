import { invoke } from "@tauri-apps/api/core";
import { browserDemoEnabled } from "./adapter";
import { hasTauriRuntime } from "./files";
import type { VehicleDescription } from "./library";
import type { ModuleReadState } from "./moduleRead";
import type { BatteryReadSnapshot, BatteryReading, ModuleRefusal } from "./contracts.generated";

/**
 * The battery (ADR-0030): what the battery monitor holds, read from the
 * modules the loaded data names — how full it is, what it is doing now, what
 * it leaks while parked, how it has aged, what the car remembers about it,
 * and, on a hybrid, the traction battery from its own module.
 *
 * The card judges nothing. A value the data describes is the number it
 * describes; a value it does not is the bytes it is. Where a band appears
 * behind a voltage it is SDD's own band, named as SDD's.
 */

// The core's own types, generated from its contract crate: not written here.
export type { BatteryReadSnapshot, BatteryReadState, BatteryReading } from "./contracts.generated";

/** What a parameter is for; the card groups by this. */
export type BatteryRole =
  | "CHARGE"
  | "VOLTAGE"
  | "CURRENT"
  | "TEMPERATURE"
  | "DRAIN"
  | "HEALTH"
  | "HISTORY"
  | "CONFIGURATION"
  | "HYBRID";

/** The order the groups are shown in: what a person asks first, first. */
export const BATTERY_ROLES: BatteryRole[] = [
  "CHARGE",
  "VOLTAGE",
  "CURRENT",
  "TEMPERATURE",
  "DRAIN",
  "HEALTH",
  "HISTORY",
  "CONFIGURATION",
  "HYBRID",
];

/** A module the read could not plan, with the reason: the core's `ModuleRefusal`. */
export type BatteryRefusal = ModuleRefusal;

export interface BatteryClient {
  getState(): Promise<BatteryReadSnapshot>;
  start(context: VehicleDescription): Promise<BatteryReadSnapshot>;
  step(): Promise<BatteryReadSnapshot>;
  finish(): Promise<BatteryReadSnapshot>;
}

export const createBatterySnapshot = (): BatteryReadSnapshot => ({
  state: "IDLE",
  readings: [],
  planned: 0,
  asked: 0,
  answered: 0,
  modules: 0,
  routeValidation: "",
  readUnixMs: null,
  sddLowVoltageMaxMv: 0,
  refused: [],
  error: null,
  reportAvailable: false,
});

/**
 * The state of charge as a number, when the run read one. The card draws the
 * bar from this and shows nothing where there is none: a battery with no
 * stated state of charge is not a battery at zero.
 */
export function stateOfCharge(snapshot: BatteryReadSnapshot): number | null {
  const row = snapshot.readings.find(
    (reading) =>
      reading.role === "CHARGE" && reading.headline && reading.value !== null,
  );
  if (row === undefined || row.value === null) return null;
  const value = Number.parseFloat(row.value.replace(",", "."));
  return Number.isFinite(value) ? value : null;
}

/** The headline readings of one role, in the order they were read. */
export function headline(
  snapshot: BatteryReadSnapshot,
  role: BatteryRole,
): BatteryReading | null {
  return (
    snapshot.readings.find(
      (reading) =>
        reading.role === role && reading.headline && reading.value !== null,
    ) ?? null
  );
}

class TauriBatteryClient implements BatteryClient {
  getState() {
    return invoke<BatteryReadSnapshot>("get_battery_state");
  }

  start(context: VehicleDescription) {
    return invoke<BatteryReadSnapshot>("start_battery_read", {
      request: { context },
    });
  }

  /**
   * The run's state as it stands. The shell moves the run by itself
   * (`run_driver`): asking here sends nothing to the car.
   */
  step() {
    return invoke<BatteryReadSnapshot>("get_battery_state");
  }

  finish() {
    return invoke<BatteryReadSnapshot>("finish_battery_read");
  }
}

/** A few rows for the browser preview, as the core hands them over; nothing behind them. */
const DEMO: Array<[string, string, BatteryRole, boolean, string, string | null]> = [
  ["0x4028", "Vehicle battery state of charge  -  Estimated", "CHARGE", true, "78", "pct"],
  ["0x402A", "Vehicle battery voltage", "VOLTAGE", true, "12.60", "V"],
  ["0x4090", "Battery current", "CURRENT", true, "-1.500", "A"],
  ["0x4029", "Vehicle battery temperature  -  Estimated", "TEMPERATURE", true, "21", "degC"],
  ["0x4025", "Average Vehicle Quiesent Current - Previous 24 Hours (mA)", "DRAIN", true, "23.0", "mA"],
  ["0x41EA", "Estimated cold cranking voltage at present state of charge", "HEALTH", true, "10.875", "V"],
  ["0x4020", "Number of Vehicle Battery Monitor Resets", "HISTORY", true, "2", null],
  ["0x4027", "Vehicle battery  -  Time in service", "HISTORY", true, "1287", "Day"],
  ["0x401E", "Cumulative Battery Charge - Ignition On", "HISTORY", false, "41.3", "x90Ah"],
  ["0x402E", "Vehicle Battery - Amp Hour Charge Loss", "HISTORY", false, "3.20", "Ah"],
  ["0x4058", "Battery Type", "CONFIGURATION", false, "41 47 4D", null],
];

class BrowserBatteryClient implements BatteryClient {
  private snapshot = createBatterySnapshot();

  getState() {
    return Promise.resolve(this.snapshot);
  }

  start() {
    if (!browserDemoEnabled()) {
      this.snapshot = {
        ...createBatterySnapshot(),
        error: {
          category: "ADAPTER_NOT_FOUND",
          message: "Adapter not found",
          technicalDetails:
            "connect and verify the adapter before reading the battery",
          stage: "ADAPTER_VALIDATION",
        },
      };
      return Promise.resolve(this.snapshot);
    }
    this.snapshot = {
      ...createBatterySnapshot(),
      state: "RUNNING",
      planned: DEMO.length,
      modules: 1,
      routeValidation: "DEMO",
      readUnixMs: Date.now(),
    };
    return Promise.resolve(this.snapshot);
  }

  step() {
    if (this.snapshot.state !== "RUNNING") return Promise.resolve(this.snapshot);
    const readings: BatteryReading[] = DEMO.map(
      ([identifier, parameter, role, isHeadline, value, unit]) => ({
        ecuFamily: "BCM",
        identifier,
        parameter,
        role,
        headline: isHeadline,
        state: "SUCCEEDED" as ModuleReadState,
        value,
        unit,
        routeId: "hs-can",
        routeValidation: "DEMO",
        rawResponseHex: "62 40 28 4E",
        negativeResponse: null,
        note: null,
        reason: null,
      }),
    );
    this.snapshot = {
      ...this.snapshot,
      state: "FINISHED",
      asked: DEMO.length,
      answered: DEMO.length,
      readings,
      reportAvailable: true,
    };
    return Promise.resolve(this.snapshot);
  }

  finish() {
    this.snapshot = {
      ...this.snapshot,
      state: "FINISHED",
      reportAvailable: true,
    };
    return Promise.resolve(this.snapshot);
  }
}

export const defaultBatteryClient: BatteryClient = hasTauriRuntime()
  ? new TauriBatteryClient()
  : new BrowserBatteryClient();
