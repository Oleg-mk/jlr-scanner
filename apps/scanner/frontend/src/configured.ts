import type { CcfReadSnapshot } from "./ccf";
import type { ModuleSurveyEntry, VehicleSurveySnapshot } from "./library";
import { saysTheSame } from "./steady";

/**
 * A module with its tests and resets as the car's configuration settled
 * them (ADR-0036, amendment of 2026-12-19, the second).
 *
 * SDD offers a procedure by what the configuration says of the car, and the
 * survey on the screen was made before the configuration was read: it could
 * only say that a reset waits for it. The read brings the rows it changed,
 * and they take the place of the survey's - for the survey they were made
 * for and for no other. A car described otherwise since is surveyed anew,
 * with the configuration already in it.
 */
export function asConfigured(
  module: ModuleSurveyEntry | null,
  survey: VehicleSurveySnapshot | null,
  routines: CcfReadSnapshot["routines"],
): ModuleSurveyEntry | null {
  if (module === null || survey === null || !routines) return module;
  if (!saysTheSame(routines.context, survey.context)) return module;
  const settled = routines.modules.find((one) => one.ecuFamily === module.ecuFamily);
  if (settled === undefined) return module;
  return {
    ...module,
    selfTests: settled.selfTests,
    acceptedOperations: settled.acceptedOperations,
  };
}
