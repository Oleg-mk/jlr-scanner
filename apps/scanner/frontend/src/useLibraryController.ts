import { useCallback, useEffect, useRef, useState } from "react";
import { pickLibrary } from "./files";
import { t } from "./i18n";
import {
  type ReadableIdentifierSummary,
  createLibrarySnapshot,
  createVehicleDescription,
  type LibraryClient,
  type LibrarySnapshot,
  type VehicleCatalogueSnapshot,
  type VehicleDescription,
  type VehicleSurveySnapshot,
  type VinDecodeSnapshot,
} from "./library";

/**
 * Where the library is remembered between launches. The path only:
 * the stamp is verified on every start, so an expired copy stops working on
 * its own date, and no second copy of the data is written anywhere.
 */
const LIBRARY_DIRECTORY_KEY = "prowlone.libraryDirectory";

function readStoredDirectory(): string {
  try {
    return window.localStorage.getItem(LIBRARY_DIRECTORY_KEY) ?? "";
  } catch {
    // A browser that refuses storage is not a reason to fail to start.
    return "";
  }
}

function storeDirectory(directory: string) {
  try {
    if (directory.trim() === "") window.localStorage.removeItem(LIBRARY_DIRECTORY_KEY);
    else window.localStorage.setItem(LIBRARY_DIRECTORY_KEY, directory);
  } catch {
    // Nothing to do: the folder is simply asked for again next time.
  }
}

function failedLibrary(error: unknown): LibrarySnapshot {
  return {
    ...createLibrarySnapshot(),
    state: "FAILED",
    message: `Data library request failed: ${
      error instanceof Error ? error.message : String(error)
    }`,
  };
}

function failedSurvey(vehicle: VehicleDescription, error: unknown): VehicleSurveySnapshot {
  return {
    context: vehicle,
    modules: [],
    reachable: 0,
    hypothesis: 0,
    unreachable: 0,
    message: `Survey failed: ${error instanceof Error ? error.message : String(error)}`,
  };
}

export function useLibraryController(client: LibraryClient) {
  const [library, setLibrary] = useState<LibrarySnapshot>(createLibrarySnapshot);
  const [directory, setDirectory] = useState(readStoredDirectory);
  /**
   * Which load is the current one. A restore of the remembered folder can
   * take tens of seconds on a large library, and the person may well choose
   * another folder while it runs; the later request wins, and the slower
   * answer of the one it replaced is dropped rather than allowed to land on
   * top of it.
   */
  const request = useRef(0);
  /**
   * True only while the folder remembered from last time is being read. It
   * is deliberately not `busy`: a restore must not take the choice away,
   * because the person's decision outranks what the application remembers.
   */
  const [restoring, setRestoring] = useState(false);
  const [vehicle, setVehicle] = useState<VehicleDescription>(createVehicleDescription);
  const [survey, setSurvey] = useState<VehicleSurveySnapshot | null>(null);
  const [catalogue, setCatalogue] = useState<VehicleCatalogueSnapshot>({ programmes: [] });
  // SDD's generic identifiers (ADR-0044): one list per loaded library,
  // read once with the catalogue and again after a load.
  const [generic, setGeneric] = useState<ReadableIdentifierSummary[]>([]);
  const [busy, setBusy] = useState(false);
  /**
   * True while the modules are being surveyed. It is deliberately not
   * `busy`: the library panel counts seconds off that flag, so a survey used
   * to make the panel two screens above claim it was reading the library
   * again, while the button the person had just pressed said nothing
   * (2026-09-16).
   */
  const [surveying, setSurveying] = useState(false);
  const [vin, setVin] = useState("");
  const [vinDecode, setVinDecode] = useState<VinDecodeSnapshot | null>(null);
  const [decodingVin, setDecodingVin] = useState(false);

  /** Which survey is the current one: a slower answer about the car as it was described before is dropped. */
  const surveyed = useRef(0);
  /** Nothing surveyed stands, and nothing being surveyed will land. */
  const dropSurvey = useCallback(() => {
    surveyed.current += 1;
    setSurveying(false);
    setSurvey(null);
  }, []);

  useEffect(() => {
    let active = true;
    void client
      .getLibrary()
      .then((next) => {
        // What the shell held before anything was asked of it. A reading
        // started since has the newer answer, so this one is dropped: it
        // would otherwise say "built-in data only" over a library that is
        // loading, or "loaded" while the folder chosen since is still being
        // read.
        if (active && request.current === 0) setLibrary(next);
      })
      .catch((error: unknown) => {
        if (active) setLibrary(failedLibrary(error));
      });
    void client
      .getCatalogue()
      .then((next) => {
        if (active) setCatalogue(next);
      })
      .catch(() => {
        if (active) setCatalogue({ programmes: [] });
      });
    void client
      .getGenericIdentifiers()
      .then((next) => {
        if (active) setGeneric(next);
      })
      .catch(() => {
        if (active) setGeneric([]);
      });
    return () => {
      active = false;
    };
  }, [client]);

  const loadFrom = useCallback(
    async (folder: string, restore: boolean) => {
      const ticket = (request.current += 1);
      if (restore) setRestoring(true);
      else setBusy(true);
      try {
        const loaded = await client.loadDirectory(folder);
        // Someone chose another folder while this one was being read. Its
        // answer belongs to a library nobody is waiting for any more.
        if (ticket !== request.current) return;
        setLibrary(loaded);
        // Remember a folder that worked, and forget one that did not: the next
        // launch reads it by itself rather than asking again.
        storeDirectory(loaded.state === "LOADED" ? folder : "");
        // A different library can answer differently; do not keep an old answer.
        dropSurvey();
        const next = await client.getCatalogue();
        if (ticket === request.current) setCatalogue(next);
        const generics = await client.getGenericIdentifiers().catch(() => []);
        if (ticket === request.current) setGeneric(generics);
      } catch (error) {
        if (ticket === request.current) setLibrary(failedLibrary(error));
      } finally {
        if (ticket === request.current) {
          setRestoring(false);
          setBusy(false);
        }
      }
    },
    [client, dropSurvey],
  );

  const load = useCallback(async () => {
    await loadFrom(directory, false);
  }, [directory, loadFrom]);

  // The folder that worked last time is read on start, without being asked
  // for again. The window stays usable while it reads, and the panel counts
  // the seconds; a folder that has gone, or a copy whose date has passed,
  // says so in the same words it would say them at any other time.
  //
  // The guard is a ref and not state on purpose. React runs this effect
  // twice on purpose in development, and a guard held in state is still
  // false the second time, so the library was read twice: the second reading
  // queued behind the first in the shell, the first one's answer was dropped
  // as superseded, and the panel counted seconds long after it had said the
  // library was loaded. A ref is already set when the second run looks.
  const restored = useRef(false);
  useEffect(() => {
    if (restored.current) return;
    restored.current = true;
    const remembered = readStoredDirectory().trim();
    if (remembered !== "") void loadFrom(remembered, true);
  }, [loadFrom]);

  /** A library chosen in the computer's own window is opened at once: nobody chooses one for anything else. */
  const chooseLibrary = useCallback(async () => {
    const chosen = await pickLibrary(t("ProwlOne library"));
    if (chosen === null) return;
    setDirectory(chosen);
    await loadFrom(chosen, false);
  }, [loadFrom]);

  const surveyOf = useCallback(
    async (car: VehicleDescription) => {
      const ticket = (surveyed.current += 1);
      setSurveying(true);
      let next: VehicleSurveySnapshot;
      try {
        next = await client.surveyVehicle(car);
      } catch (error) {
        next = failedSurvey(car, error);
      }
      if (ticket !== surveyed.current) return;
      setSurvey(next);
      setSurveying(false);
    },
    [client],
  );
  const runSurvey = useCallback(() => surveyOf(vehicle), [surveyOf, vehicle]);

  /**
   * The car described otherwise. A survey answers for one description, and
   * the modules a check asks come from it: an engine chosen after the survey
   * used to change nothing until somebody surveyed the car again. The same
   * programme is surveyed again by itself - it transmits nothing; another
   * one is another car, and waits to be described.
   */
  const describe = useCallback(
    (car: VehicleDescription) => {
      setVehicle(car);
      if (survey === null && !surveying) return;
      const known = catalogue.programmes.some((entry) => entry.program === car.vehicleProgram);
      if (known && car.vehicleProgram === vehicle.vehicleProgram) {
        void surveyOf(car);
        return;
      }
      dropSurvey();
    },
    [catalogue, dropSurvey, survey, surveyOf, surveying, vehicle.vehicleProgram],
  );

  const decodeVin = useCallback(async () => {
    setDecodingVin(true);
    try {
      const decoded = await client.decodeVin(vin);
      setVinDecode(decoded);
      // Pre-select what the tables established; the tester confirms or corrects.
      const programme = catalogue.programmes.find((entry) => entry.program === decoded.program);
      if (programme !== undefined) {
        const marker =
          decoded.modelYear === null
            ? undefined
            : programme.markers.find(
                (entry) =>
                  entry.modelYearFrom !== null &&
                  entry.modelYearFrom <= decoded.modelYear! &&
                  // The last breakpoint's range is open above (no to-year).
                  (entry.modelYearTo ?? Number.POSITIVE_INFINITY) >= decoded.modelYear!,
              );
        setVehicle((current) => ({
          ...current,
          vehicleProgram: programme.program,
          yearBreakpoint: marker?.marker ?? null,
          modelYear: marker?.modelYearFrom ?? decoded.modelYear,
          // Only what the words point at without doubt, for the person to
          // confirm; otherwise the engine stays theirs to choose.
          powertrain: decoded.suggestedPowertrain ?? null,
          variant: decoded.suggestedVariant ?? null,
        }));
        dropSurvey();
      }
    } catch (error) {
      setVinDecode({
        vin,
        valid: false,
        message: `VIN decoding failed: ${error instanceof Error ? error.message : String(error)}`,
        decodeModel: null,
        candidates: [],
        program: null,
        modelYear: null,
        attributes: [],
        tableVersion: null,
      });
    } finally {
      setDecodingVin(false);
    }
  }, [catalogue, client, dropSurvey, vin]);

  return {
    library,
    catalogue,
    generic,
    vin,
    setVin,
    vinDecode,
    decodingVin,
    decodeVin,
    directory,
    setDirectory,
    chooseLibrary,
    vehicle,
    describe,
    survey,
    busy,
    restoring,
    surveying,
    load,
    runSurvey,
  };
}
