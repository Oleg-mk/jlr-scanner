import {
  markerLabel,
  type ModuleSurveyEntry,
  type VehicleCatalogueSnapshot,
  type VehicleDescription,
  type VehicleSurveySnapshot,
} from "./library";

/**
 * The variants to offer: those SDD's data pairs with the chosen engine, so
 * the diesels' 2.7 and 3.0 are not offered under a Discovery 4's V8 (the
 * first tester, 2026-11-12); every variant while no engine is chosen, or
 * when the snapshot predates the pairing.
 */
export function variantsFor(
  programme: { variants: string[]; variantsByPowertrain?: { powertrain: string; variants: string[] }[] } | undefined,
  powertrain: string | null,
): string[] {
  if (programme === undefined) return [];
  const pairs = programme.variantsByPowertrain;
  if (powertrain === null || pairs === undefined || pairs.length === 0) return programme.variants;
  return pairs.find((pair) => pair.powertrain === powertrain)?.variants ?? [];
}

/** A detail of the car that was not chosen, and what it may be. */
export interface MissingDetail {
  detail: "years" | "engine" | "variant";
  options: { value: string; text: string }[];
  /** The same car with this one chosen. */
  choose: (value: string) => VehicleDescription;
  /** The modules whose data turns on it: no read reaches them until then. */
  leavesOut: ModuleSurveyEntry[];
}

/**
 * What a check of this car would leave out for want of a detail, and the
 * detail to choose: the model years, then the engine, then the engine's
 * variant, as the car's card asks for them. The first tester checked an
 * F-Type with no engine chosen; its engine module was never asked, and the
 * only word of it was inside the module itself (2026-12-15). `null` when no
 * module is left out, or when everything there is to choose is chosen.
 */
export function missingDetail(
  survey: VehicleSurveySnapshot | null,
  catalogue: VehicleCatalogueSnapshot,
): MissingDetail | null {
  if (survey === null) return null;
  const leavesOut = survey.modules.filter(
    (module) => module.applicability === "INSUFFICIENT_CONTEXT",
  );
  const car = survey.context;
  const programme = catalogue.programmes.find((entry) => entry.program === car.vehicleProgram);
  if (leavesOut.length === 0 || programme === undefined) return null;
  const same = (value: string) => ({ value, text: value });
  if (car.yearBreakpoint === null) {
    return {
      detail: "years",
      options: programme.markers.map((entry) => ({ value: entry.marker, text: markerLabel(entry) })),
      choose: (value) => ({
        ...car,
        yearBreakpoint: value,
        modelYear: programme.markers.find((entry) => entry.marker === value)?.modelYearFrom ?? null,
      }),
      leavesOut,
    };
  }
  if (car.powertrain === null) {
    return programme.powertrains.length === 0
      ? null
      : {
          detail: "engine",
          options: programme.powertrains.map(same),
          choose: (value) => ({ ...car, powertrain: value, variant: null }),
          leavesOut,
        };
  }
  const variants = car.variant === null ? variantsFor(programme, car.powertrain) : [];
  return variants.length === 0
    ? null
    : {
        detail: "variant",
        options: variants.map(same),
        choose: (value) => ({ ...car, variant: value }),
        leavesOut,
      };
}
