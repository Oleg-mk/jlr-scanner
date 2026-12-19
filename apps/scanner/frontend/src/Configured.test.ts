import { describe, expect, it } from "vitest";
import type { CcfReadSnapshot } from "./ccf";
import { asConfigured } from "./configured";
import type { ModuleSurveyEntry, VehicleSurveySnapshot } from "./library";

type Routines = NonNullable<CcfReadSnapshot["routines"]>;

const car = {
  vehicleProgram: "L319",
  modelYear: 2010,
  powertrain: "V6DIESEL",
  variant: null,
  market: null,
  yearBreakpoint: "MY10",
};

function module(ecuFamily: string, withheld: string | null): ModuleSurveyEntry {
  return {
    ecuFamily,
    selfTests: [],
    acceptedOperations: [{ kind: "ROUTINE", identifier: "0x0406", withheld }],
  } as unknown as ModuleSurveyEntry;
}

function survey(context: object): VehicleSurveySnapshot {
  return { context, modules: [] } as unknown as VehicleSurveySnapshot;
}

function routines(context: object, ecuFamily: string): Routines {
  return {
    context,
    modules: [{ ecuFamily, selfTests: [], acceptedOperations: module(ecuFamily, null).acceptedOperations ?? [] }],
  } as unknown as Routines;
}

/**
 * SDD offers a procedure by the car's configuration (ADR-0036, 2026-12-19).
 * A survey made before the configuration was read says a reset waits for
 * it; the read brings the rows it settled, and the screen shows those.
 */
describe("a module as the configuration settled it", () => {
  const waiting = module("DSM", "CONFIGURATION_NOT_READ");

  it("takes its rows from the read made for the same survey", () => {
    const shown = asConfigured(waiting, survey({ ...car }), routines({ ...car }, "DSM"));
    expect(shown?.acceptedOperations?.[0].withheld).toBeNull();
    // The module itself is left as the survey gave it.
    expect(waiting.acceptedOperations?.[0].withheld).toBe("CONFIGURATION_NOT_READ");
  });

  it("keeps the survey's rows where the read changed nothing of this module", () => {
    expect(asConfigured(waiting, survey({ ...car }), routines({ ...car }, "TCM"))).toBe(waiting);
  });

  it("keeps the survey's rows for a car described otherwise since", () => {
    const other = survey({ ...car, powertrain: "V8NA" });
    expect(asConfigured(waiting, other, routines({ ...car }, "DSM"))).toBe(waiting);
  });

  it("keeps the survey's rows before any configuration was read", () => {
    expect(asConfigured(waiting, survey({ ...car }), null)).toBe(waiting);
    expect(asConfigured(waiting, survey({ ...car }), undefined)).toBe(waiting);
    expect(asConfigured(null, survey({ ...car }), routines({ ...car }, "DSM"))).toBeNull();
  });
});
