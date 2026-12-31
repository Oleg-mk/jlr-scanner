import { invoke } from "@tauri-apps/api/core";
import { demoCatalogue, demoSurvey } from "./demoVehicle";
import { browserDemoEnabled } from "./adapter";
import { t } from "./i18n";
import type {
  LibrarySnapshot,
  LiveLists,
  ReadableIdentifierSummary,
  VehicleCatalogueSnapshot,
  VehicleContextInput,
  VehicleSurveySnapshot,
  VinDecodeSnapshot,
} from "./contracts.generated";

// The core's own types, generated from its contract crate: not written here.
export type {
  AcceptedOperationSummary,
  DecodedAttribute,
  GatewaySummary,
  LibraryIssue,
  LibraryIssueIntegrity,
  LibrarySnapshot,
  LibraryState,
  ManifestFailure,
  MarkerEntry,
  ModuleApplicability,
  ModuleSurveyEntry,
  PowertrainVariants,
  ProgrammeEntry,
  ReadableIdentifierSummary,
  RouteStatus,
  RouteSummary,
  SelfTestSummary,
  VehicleCatalogueSnapshot,
  VehicleSurveySnapshot,
  VinDecodeSnapshot,
} from "./contracts.generated";

/**
 * What the user states about the car, in the terms SDD qualifies data by:
 * the core's `VehicleContextInput`, under the name the interface gives it.
 */
export type VehicleDescription = VehicleContextInput;

export interface LibraryClient {
  getLibrary(): Promise<LibrarySnapshot>;
  loadDirectory(directory: string): Promise<LibrarySnapshot>;
  getCatalogue(): Promise<VehicleCatalogueSnapshot>;
  surveyVehicle(vehicle: VehicleDescription): Promise<VehicleSurveySnapshot>;
  decodeVin(vin: string): Promise<VinDecodeSnapshot>;
  /**
   * SDD's generic identifiers (ADR-0044): the catalogue's entries tied to no
   * module and no car, one list for the whole library. Offered to every
   * module as SDD offers them; the module declines what it does not hold.
   */
  getGenericIdentifiers(): Promise<ReadableIdentifierSummary[]>;
}

export const createLibrarySnapshot = (): LibrarySnapshot => ({
  state: "NOT_LOADED",
  directory: null,
  manifestsLoaded: 0,
  manifestsFailed: 0,
  sources: 0,
  records: 0,
  failures: [],
  issue: null,
  message: "Built-in data only.",
});

export const createVehicleDescription = (): VehicleDescription => ({
  vehicleProgram: "",
  modelYear: null,
  powertrain: null,
  variant: null,
  market: null,
  yearBreakpoint: null,
});

class TauriLibraryClient implements LibraryClient {
  getLibrary() {
    return invoke<LibrarySnapshot>("get_data_library");
  }

  loadDirectory(directory: string) {
    return invoke<LibrarySnapshot>("load_data_library", { directory });
  }

  getCatalogue() {
    return invoke<VehicleCatalogueSnapshot>("get_vehicle_catalogue");
  }

  /** Each module with all that may be read of it: by SDD's live list as well as by its catalogue (ADR-0061). */
  async surveyVehicle(vehicle: VehicleDescription) {
    const survey = await invoke<VehicleSurveySnapshot>("survey_vehicle", { context: vehicle });
    const ecuFamilies = survey.modules.map((module) => module.ecuFamily);
    const lists = await invoke<LiveLists>("live_lists", { request: { context: vehicle, ecuFamilies } }).catch(() => ({ modules: [] }));
    const listed = new Map(lists.modules.map((module) => [module.ecuFamily, module.identifiers]));
    return {
      ...survey,
      modules: survey.modules.map((module) => ({ ...module, readableIdentifiers: listed.get(module.ecuFamily) ?? module.readableIdentifiers })),
    };
  }

  decodeVin(vin: string) {
    return invoke<VinDecodeSnapshot>("decode_vin", { vin });
  }

  getGenericIdentifiers() {
    return invoke<ReadableIdentifierSummary[]>("get_generic_identifiers");
  }
}

/** The browser preview has no file system and no data; it says so. */
class BrowserLibraryClient implements LibraryClient {
  getLibrary(): Promise<LibrarySnapshot> {
    return Promise.resolve({
      ...createLibrarySnapshot(),
      message: browserDemoEnabled()
        ? "Simulator UI preview: the survey below shows synthetic modules only."
        : "Loading a data directory needs the desktop application.",
    });
  }

  loadDirectory(): Promise<LibrarySnapshot> {
    return Promise.resolve({
      ...createLibrarySnapshot(),
      state: "FAILED",
      message: "Loading a data directory needs the desktop application.",
    });
  }

  getCatalogue(): Promise<VehicleCatalogueSnapshot> {
    if (!browserDemoEnabled()) return Promise.resolve({ programmes: [] });
    return Promise.resolve(demoCatalogue);
  }

  /** A few of SDD's generic values for the preview; nothing behind them. */
  getGenericIdentifiers(): Promise<ReadableIdentifierSummary[]> {
    if (!browserDemoEnabled()) return Promise.resolve([]);
    return Promise.resolve(
      (
        [
          ["0xF40C", "Engine speed", true],
          ["0xF411", "Absolute throttle position", true],
          ["0xF443", "Absolute load value", true],
          ["0x032F", "Actual variable valve timing position  -  Exhaust valve  -  Bank 1", true],
          ["0x0412", "Accelerator pedal  -  Stored maximum pedal depression", false],
        ] as const
      ).map(([identifier, name, quantity]) => ({
        identifier,
        parameters: [name],
        quantity,
        qualification: "generic" as const,
      })),
    );
  }

  surveyVehicle(vehicle: VehicleDescription): Promise<VehicleSurveySnapshot> {
    if (!browserDemoEnabled()) {
      return Promise.resolve({
        context: vehicle,
        modules: [],
        reachable: 0,
        hypothesis: 0,
        unreachable: 0,
        message: "Surveying a vehicle needs the desktop application.",
      });
    }
    return Promise.resolve(demoSurvey(vehicle));
  }

  decodeVin(vin: string): Promise<VinDecodeSnapshot> {
    const normalised = vin.replace(/[\s-]/g, "").toUpperCase();
    if (!browserDemoEnabled() || !normalised.startsWith("SYN")) {
      return Promise.resolve({
        vin: normalised,
        valid: normalised.length === 17,
        message: "Decoding a VIN needs the desktop application and its data.",
        decodeModel: null,
        candidates: [],
        program: null,
        modelYear: null,
        attributes: [],
        tableVersion: null,
      });
    }
    return Promise.resolve({
      vin: normalised,
      valid: true,
      message: "Synthetic preview: SDD's VIN tables read this as SYNTHA, model year 2010.",
      decodeModel: 1,
      candidates: [1],
      program: "SYNTHA",
      modelYear: 2010,
      attributes: [
        { name: "Brand", value: "Synthetic" },
        { name: "Model", value: "SYNTHA" },
        { name: "ModelYear", value: "2010" },
      ],
      tableVersion: "Synthetic VIN chart",
    });
  }
}

function hasTauriRuntime() {
  return (
    typeof window !== "undefined" &&
    "__TAURI_INTERNALS__" in (window as Window & { __TAURI_INTERNALS__?: unknown })
  );
}

export const defaultLibraryClient: LibraryClient = hasTauriRuntime()
  ? new TauriLibraryClient()
  : new BrowserLibraryClient();

/**
 * The model years a catalogue marker stands for, as shown to the user. The
 * programme's last breakpoint has no later one to close it, so the data
 * leaves its range open above; it is said as "from <year>", not as that one
 * year (an L322 of 2012 belongs to MY10, SDD's last L322 breakpoint).
 */
export function markerLabel(marker: { marker: string; modelYearFrom: number | null; modelYearTo: number | null }) {
  if (marker.modelYearFrom === null) return marker.marker;
  if (marker.modelYearTo === null) {
    return `${t("from {year}", { year: marker.modelYearFrom })} (${marker.marker})`;
  }
  const to = marker.modelYearTo !== marker.modelYearFrom ? `–${marker.modelYearTo}` : "";
  return `${marker.modelYearFrom}${to} (${marker.marker})`;
}
