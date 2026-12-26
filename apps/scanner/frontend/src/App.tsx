import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import {
  LanguageContext,
  WordsContext,
  languages,
  readStoredLanguage,
  setCurrentLanguage,
  t,
  type Language,
} from "./i18n";
import type { AdapterClient } from "./adapter";
import {
  defaultParameterNameClient,
  loadParameterNames,
  type ParameterNameClient,
} from "./parameterNames";
import {
  BENCH_SCENARIO_DEFAULT,
  browserDemoEnabled,
  defaultAdapterClient,
  isBench,
} from "./adapter";
import type { CaptureClient } from "./capture";
import { defaultCaptureClient } from "./capture";
import {
  AdapterPanel,
  BatteryCard,
  BatteryPanel,
  CapturePanel,
  CcfPanel,
  DiagnosticPanel,
  FaultSummary,
  LibraryPanel,
  LiveReadPanel,
  MileagePanel,
  ModuleDetails,
  NetworkMap,
  PassportPanel,
  ReportPanel,
  SessionPanel,
  StandardObdPanel,
  VehicleCard,
} from "./components/panels";
import { BatteryPrecondition } from "./components/BatteryPrecondition";
import { batteryPreconditionText } from "./batteryFormat";
import { latestVoltage } from "./voltage";
import { useConnectorVoltage } from "./useConnectorVoltage";
import { hasTauriRuntime } from "./files";
import { useHelpLanguage } from "./helpLanguage";
import type { RailVehicle } from "./components/SessionPanel";
import { StatusBadge } from "./components/StatusBadge";
import type { DiagnosticClient } from "./diagnostic";
import { defaultDiagnosticClient } from "./diagnostic";
import type { LibraryClient, ModuleSurveyEntry } from "./library";
import { defaultLibraryClient, markerLabel } from "./library";
import type { ModuleReadClient, ModuleReadSnapshot } from "./moduleRead";
import { defaultModuleReadClient, FAULT_CODE_OPERATIONS } from "./moduleRead";
import { missingDetail } from "./missingDetail";
import { checkableModules, configurationWord, lanes } from "./networkMap";
import { startNewSession } from "./newSession";
import { useSame } from "./steady";
import { asConfigured } from "./configured";
import type { SessionReportClient } from "./sessionReport";
import type { SessionStep } from "./sessionReport";
import { defaultSessionReportClient, sessionSteps } from "./sessionReport";
import { useAdapterController } from "./useAdapterController";
import { engineImageUrl } from "./engineArt";
import { bodyFor, vehicleImageUrl } from "./vehicleBody";
import { useCaptureController } from "./useCaptureController";
import { useDiagnosticController } from "./useDiagnosticController";
import { useLibraryController } from "./useLibraryController";
import { useLiveReadController } from "./useLiveReadController";
import { useMileageController } from "./useMileageController";
import { defaultMileageClient, type MileageClient } from "./mileage";
import { usePassportController } from "./usePassportController";
import { defaultPassportClient, type PassportClient } from "./passport";
import { useBatteryController } from "./useBatteryController";
import { useCcfController } from "./useCcfController";
import { defaultBatteryClient, type BatteryClient } from "./battery";
import { defaultCcfClient, type CcfClient } from "./ccf";
import { defaultLiveReadClient, type LiveReadClient } from "./liveRead";
import { useStandardObdController } from "./useStandardObdController";
import { defaultStandardObdClient, type StandardObdClient } from "./standardObd";
import { useModuleReadController } from "./useModuleReadController";
import { useNetworkCheckController } from "./useNetworkCheckController";
import { useSessionReportController } from "./useSessionReportController";
import { ConfirmDialog } from "./components/ConfirmDialog";
import { DaySwitch } from "./components/DaySwitch";
import { LIVE_READINGS_HEADING } from "./components/LiveReadPanel";
import { FAULT_SUMMARY_HEADING, ReadEnded, type EndedRead } from "./components/ReadEnded";
import { defaultServiceClient, type DtcClearSnapshot, type ServiceClient } from "./serviceMode";
import { defaultRoutineRunClient, type RoutineRunClient } from "./routineRun";
import { useRoutineRunController } from "./useRoutineRunController";
import { defaultSubNetworkClient, type SubNetworkClient } from "./subNetworkRead";
import { useSubNetworkController } from "./useSubNetworkController";
import { useServiceModeController } from "./useServiceModeController";
import { useGlide } from "./useGlide";
import { usePinnedFrame } from "./usePinnedFrame";
import { useReadEnd } from "./useReadEnd";
import emblem from "../../../look/brand/prowlone.png";
import { startFrame } from "../../../look/frame";
import "./styles.css";

interface AppProps {
  client?: AdapterClient;
  diagnosticClient?: DiagnosticClient;
  libraryClient?: LibraryClient;
  standardObdClient?: StandardObdClient;
  liveReadClient?: LiveReadClient;
  mileageClient?: MileageClient;
  passportClient?: PassportClient;
  ccfClient?: CcfClient;
  batteryClient?: BatteryClient;
  captureClient?: CaptureClient;
  moduleReadClient?: ModuleReadClient;
  sessionReportClient?: SessionReportClient;
  /** The service mode and its operations (ADR-0036). */
  serviceClient?: ServiceClient;
  /** The self tests of stage 2, step 2 (ADR-0036), stepped by the interface. */
  routineRunClient?: RoutineRunClient;
  routineStepMs?: number;
  /** The modules behind a gateway (ADR-0036, amendment of 2026-12-17). */
  subNetworkClient?: SubNetworkClient;
  subNetworkLookMs?: number;
  parameterNameClient?: ParameterNameClient;
  pollIntervalMs?: number;
  /** What restarts the interface once the shell has dropped the session; reloads the page by default. */
  onNewSession?: () => void;
}

const stepLabel = { done: "done", next: "next", todo: "to do" } as const;

/**
 * The interface follows the session: each section below does one or two of
 * its steps, in order, and the rail on the left is the same list.
 */
const sections: Array<{ id: string; title: string; steps: SessionStep["id"][] }> = [
  { id: "prepare", title: "Preparation", steps: ["adapter", "library"] },
  { id: "vehicle", title: "Vehicle", steps: ["vehicle"] },
  { id: "network", title: "Module network", steps: ["survey", "read", "live"] },
  { id: "listen", title: "Listening and standard OBD-II", steps: ["capture"] },
  { id: "report", title: "Session report", steps: ["save"] },
];

function sectionOf(stepId: SessionStep["id"]) {
  return sections.find((section) => section.steps.includes(stepId)) ?? sections[0];
}

function sectionState(steps: SessionStep[], ids: SessionStep["id"][]) {
  const own = steps.filter((step) => ids.includes(step.id));
  if (own.some((step) => step.state === "next")) return "next" as const;
  // What is optional does not hold back a section that has more than that.
  const needed = own.filter((step) => !step.optional);
  if ((needed.length > 0 ? needed : own).every((step) => step.state === "done")) return "done" as const;
  return "todo" as const;
}

function stepNumbers(steps: SessionStep[], ids: SessionStep["id"][]) {
  const numbers = steps
    .map((step, index) => (ids.includes(step.id) ? index + 1 : null))
    .filter((number): number is number => number !== null);
  if (numbers.length === 2 && numbers[1] === numbers[0] + 1) return `${numbers[0]}–${numbers[1]}`;
  return numbers.join(", ");
}

/** No survey yet: the same nothing at every drawing. */
const NO_MODULES: ModuleSurveyEntry[] = [];

/** How often the age of a reading, which is said in minutes, is looked at again. */
const AGE_INTERVAL_MS = 15_000;

/** The time, for what is said of a reading's age while nothing else changes. */
function useNow(): number {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const timer = window.setInterval(() => setNow(Date.now()), AGE_INTERVAL_MS);
    return () => window.clearInterval(timer);
  }, []);
  return now;
}

/**
 * A read as the session holds it: the read itself once it has ended, nothing
 * before the first one and nothing while it runs, so that the session is
 * counted once for a read and not at its every step.
 */
function recorded<T extends { state: string }>(snapshot: T): T | null {
  return snapshot.state === "IDLE" || snapshot.state === "RUNNING" ? null : snapshot;
}

function jumpTo(sectionId: string) {
  const element = document.getElementById(`section-${sectionId}`);
  if (element && typeof element.scrollIntoView === "function") {
    element.scrollIntoView({ behavior: "smooth", block: "start" });
  }
}

/** Goes to the panel under this heading, wherever on the page it stands. */
function showPanel(headingId: string) {
  const panel = document.getElementById(headingId)?.closest("section");
  if (panel && typeof panel.scrollIntoView === "function") {
    panel.scrollIntoView({ behavior: "smooth", block: "start" });
  }
}

export function App({
  client = defaultAdapterClient,
  diagnosticClient = defaultDiagnosticClient,
  libraryClient = defaultLibraryClient,
  standardObdClient = defaultStandardObdClient,
  liveReadClient = defaultLiveReadClient,
  mileageClient = defaultMileageClient,
  passportClient = defaultPassportClient,
  ccfClient = defaultCcfClient,
  batteryClient = defaultBatteryClient,
  captureClient = defaultCaptureClient,
  moduleReadClient = defaultModuleReadClient,
  sessionReportClient = defaultSessionReportClient,
  serviceClient = defaultServiceClient,
  routineRunClient = defaultRoutineRunClient,
  routineStepMs = 1000,
  subNetworkClient = defaultSubNetworkClient,
  subNetworkLookMs,
  parameterNameClient = defaultParameterNameClient,
  pollIntervalMs,
  onNewSession,
}: AppProps) {
  const [language, setLanguage] = useState<Language>(() => {
    const stored = readStoredLanguage();
    setCurrentLanguage(stored);
    return stored;
  });
  const chooseLanguage = useCallback((next: Language) => {
    setCurrentLanguage(next);
    setLanguage(next);
  }, []);
  // The parameter names (ADR-0025) are compiled into the application, not
  // carried by the loaded library. Fetch them once per language; until they
  // arrive, and for English, every name stays as SDD wrote it.
  const [namesLoaded, setNamesLoaded] = useState(0);
  useEffect(() => {
    let live = true;
    void loadParameterNames(language, parameterNameClient).then((changed) => {
      if (live && changed) setNamesLoaded((count) => count + 1);
    });
    return () => {
      live = false;
    };
  }, [language, parameterNameClient]);
  const [helpLanguage] = useHelpLanguage(language);
  const now = useNow();
  const library = useLibraryController(libraryClient);
  const capture = useCaptureController(captureClient, library.vehicle);
  const surveyModules = library.survey?.modules ?? NO_MODULES;
  const moduleRead = useModuleReadController(moduleReadClient, surveyModules, library.vehicle);
  const controller = useAdapterController(client, pollIntervalMs);
  const adapterReady =
    controller.snapshot.state === "CONNECTED" &&
    controller.snapshot.boardCommunication === "VERIFIED";
  const diagnostic = useDiagnosticController(diagnosticClient, adapterReady);
  const standardObd = useStandardObdController(standardObdClient, library.vehicle);
  const liveRead = useLiveReadController(liveReadClient, library.vehicle);
  const mileage = useMileageController(mileageClient, library.vehicle);
  const passport = usePassportController(passportClient, library.vehicle);
  const ccf = useCcfController(ccfClient, library.vehicle);
  const battery = useBatteryController(batteryClient, library.vehicle);
  // Every module's latest read, from single reads and from the network check
  // alike; what the map colours its nodes by.
  const [results, setResults] = useState<Record<string, ModuleReadSnapshot>>({});
  // Every module's latest read of its codes, kept apart: a read of a part number
  // after it is the module's latest read, and leaves its codes where they were
  // in the list and on the map (2026-12-22).
  const [codeReads, setCodeReads] = useState<Record<string, ModuleReadSnapshot>>({});
  const recordResult = useCallback((snapshot: ModuleReadSnapshot) => {
    if (snapshot.ecuFamily === "") return;
    setResults((previous) => ({ ...previous, [snapshot.ecuFamily]: snapshot }));
    if (FAULT_CODE_OPERATIONS.includes(snapshot.operation)) {
      setCodeReads((previous) => ({ ...previous, [snapshot.ecuFamily]: snapshot }));
    }
  }, []);
  const mapResults = useMemo(() => ({ ...results, ...codeReads }), [results, codeReads]);
  const check = useNetworkCheckController(
    moduleReadClient,
    captureClient,
    library.vehicle,
    recordResult,
  );
  const session = useSessionReportController(sessionReportClient, check.progress !== null);
  // The bench (ADR-0020): a virtual vehicle behind a stand-in adapter. The
  // whole screen says so, and the session is bench-only or real-only.
  const bench = isBench(controller.snapshot);
  const beginNewSession = useCallback(async () => {
    const confirmed = await startNewSession({
      title: t("Start a new session?"),
      message: t(
        "The report, the survey and the reads of this session are dropped unless saved. The adapter stays connected and the library stays loaded.",
      ),
      confirmLabel: t("Start"),
      cancelLabel: t("Cancel"),
    });
    if (!confirmed) return;
    if (onNewSession) onNewSession();
    else window.location.reload();
  }, [onNewSession]);
  const sessionMode = session.snapshot.mode;
  const sessionHasRecords = session.snapshot.reportAvailable;
  const { connect: connectReal, connectBench: connectBenchAdapter } = controller;
  /**
   * A session is on the bench or on a car, never both: switching while the
   * session holds records of the other kind starts a new session first, on
   * the user's confirmation, and the shell refuses the switch regardless.
   */
  const switchMode = useCallback(
    async (wanted: "bench" | "real", connect: () => Promise<void>) => {
      if (sessionHasRecords && sessionMode !== wanted) {
        let confirmed = false;
        try {
          confirmed = await startNewSession({
            title: t("Start a new session?"),
            message: t(
              "A session is either on the bench or on a car, never both. The report, the survey and the reads of this session are dropped unless saved.",
            ),
            confirmLabel: t("Start"),
            cancelLabel: t("Cancel"),
          });
        } catch (error) {
          // The shell could not ask. Saying so beats doing nothing.
          controller.reportRefusal(
            t("This session already holds records, and the question about starting a new one could not be asked."),
            error instanceof Error ? error.message : String(error),
          );
          return;
        }
        if (!confirmed) {
          controller.reportRefusal(
            t(
              "Nothing was connected: a session is either on the bench or on a car, and this one already holds records. Start a new session to change over.",
            ),
            null,
          );
          return;
        }
        await connect();
        if (onNewSession) onNewSession();
        else window.location.reload();
        return;
      }
      await connect();
    },
    [controller, onNewSession, sessionHasRecords, sessionMode],
  );
  const connectAdapter = useCallback(() => switchMode("real", connectReal), [connectReal, switchMode]);
  const connectBench = useCallback(
    (scenario: number) => switchMode("bench", () => connectBenchAdapter(scenario)),
    [connectBenchAdapter, switchMode],
  );

  // A clear that read the module again says what the module holds now; the
  // list of what the car answered follows it, so a cleared module leaves
  // the list and one whose codes returned at once stays on it. The read
  // that found the codes is in the report, whole, under the clear.
  // The link of the read the person sees for a module: the fault-code read first, the one a clear
  // erases; a clear or a routine named by it is sent only while the cable is on that car (2026-12-22).
  const linkOf = (family: string) => (codeReads[family] ?? results[family])?.link ?? 0;
  // One account of a module's codes (the re-audit of 2026-12-22, finding 07): what a clear or a routine leaves goes to
  // the module's codes and, where its latest read is a read of its codes, to that too, so that the card, the list and
  // the map say the same. `null` is not known: the module was not read again after what may have changed its codes, and
  // it is neither on the list with the codes it had nor among the modules without any.
  const setCodesOf = useCallback((family: string, dtcs: ModuleReadSnapshot["dtcs"] | null) => {
    const after = (previous: Record<string, ModuleReadSnapshot>, ofCodesOnly: boolean) => {
      const known = previous[family];
      if (known === undefined || (ofCodesOnly && !FAULT_CODE_OPERATIONS.includes(known.operation))) return previous;
      const next: ModuleReadSnapshot =
        dtcs === null
          ? { ...known, state: "FAILED", dtcs: [], negativeResponse: null, error: null }
          : { ...known, dtcs };
      return { ...previous, [family]: next };
    };
    setCodeReads((previous) => after(previous, false));
    setResults((previous) => after(previous, true));
  }, []);
  const applyClear = useCallback(
    (cleared: DtcClearSnapshot) => {
      // Refused, or not made: the module holds what it held (2026-12-22).
      if (cleared.state !== "CLEARED" && cleared.state !== "UNKNOWN") return;
      setCodesOf(cleared.ecuFamily, cleared.codesAfter);
    },
    [setCodesOf],
  );
  // The service mode (ADR-0036): the session's own switch, behind one
  // consent; the shell keeps the truth of it in the session snapshot.
  const service = useServiceModeController(
    serviceClient,
    library.vehicle,
    session.snapshot.serviceMode,
    session.refresh,
    applyClear,
  );
  // The self test (ADR-0036, step 2): the shell runs it, the interface
  // steps it and shows it under the test it is for.
  const routine = useRoutineRunController(
    routineRunClient,
    library.vehicle,
    session.snapshot.serviceMode,
    session.refresh,
    routineStepMs,
  );
  // A run that has ended may have changed what the module holds: its codes are what it was read with again, or not
  // known, as after a clear - once per run, the list, the card and the map alike (2026-12-22).
  const appliedRun = useRef<number | null>(null);
  useEffect(() => {
    const run = routine.snapshot;
    const ended = ["COMPLETED", "STOPPED", "TIMED_OUT", "UNKNOWN"].includes(run.state);
    if (!ended || run.ecuFamily === "" || run.startedUnixMs === null || appliedRun.current === run.startedUnixMs) return;
    // The record of the run is not ready until the module has been read again.
    if (!run.reportAvailable) return;
    appliedRun.current = run.startedUnixMs;
    setCodesOf(run.ecuFamily, run.codesAfter);
  }, [routine.snapshot, setCodesOf]);
  // The modules behind a gateway (ADR-0036, amendment of 2026-12-17): what
  // they answer joins the car's other answers, on the map and in the list.
  const behindGateway = useSubNetworkController(
    subNetworkClient,
    library.vehicle,
    recordResult,
    session.refresh,
    subNetworkLookMs,
  );
  // The network check reads the car's configuration first when this session
  // has none, so every optional module's silence is read against it
  // (ADR-0046): the owner's order - the car's blocks, then which of them its
  // configuration says it has, then which answered.
  // A whole-car read whose result appears out of sight of its button says
  // that it has ended, and leads there (`ReadEnded`).
  const [ended, setEnded] = useState<EndedRead | null>(null);
  const [faultsShown, setFaultsShown] = useState(0);
  // The lists that wait, closed, until they are asked for, by heading.
  const [listsAsked, setListsAsked] = useState<Record<string, number>>({});
  const mileageEnd = useReadEnd(mileage.snapshot, () =>
    setEnded({ read: "MILEAGE", snapshot: mileage.snapshot }),
  );
  const passportEnd = useReadEnd(passport.snapshot, () =>
    setEnded({ read: "PASSPORTS", snapshot: passport.snapshot }),
  );
  const ccfEnd = useReadEnd(ccf.snapshot, () =>
    setEnded({ read: "CONFIGURATION", snapshot: ccf.snapshot }),
  );
  const showEnded = useCallback((heading: string) => {
    setEnded(null);
    if (heading === FAULT_SUMMARY_HEADING) setFaultsShown((times) => times + 1);
    else setListsAsked((before) => ({ ...before, [heading]: (before[heading] ?? 0) + 1 }));
    showPanel(heading);
  }, []);
  const surveyed = useRef(library.survey);
  // With the drawing and not after it: a check begun the moment its button
  // appeared would take the car for another one at its end (2026-12-19).
  useLayoutEffect(() => {
    surveyed.current = library.survey;
  }, [library.survey]);
  const runCcfToEnd = ccf.runToEnd;
  const ccfReadings = ccf.snapshot.readings.length;
  const runCheck = check.run;
  const recountReport = session.refresh;
  const checkAll = useCallback(
    async (modules: ModuleSurveyEntry[]) => {
      const car = surveyed.current;
      if (ccfReadings === 0) await runCcfToEnd();
      const end = await runCheck(modules);
      // A silent bus was listened to after the last module answered.
      await recountReport();
      // Another car surveyed meanwhile: the count is not about it.
      if (end !== null && surveyed.current === car) setEnded({ read: "CHECK", end });
    },
    [ccfReadings, recountReport, runCcfToEnd, runCheck],
  );
  // The voltage at the connector, the whole time an adapter is connected
  // (ADR-0030, amended 2026-11-15): never during a live run, a capture or
  // the network check (ADR-0043, amended 2026-11-30, decision 14 - an
  // adapter that is choking is not helped by a third party knocking every
  // five seconds), and again as soon as a recorded operation ends.
  const connectorVoltage = useConnectorVoltage(
    client,
    adapterReady,
    liveRead.running || capture.busy || check.progress !== null || behindGateway.inUse,
    session.snapshot,
  );
  // What was read of a car stands while the cable is on that car (ADR-0036, amended 2026-12-22): its
  // configuration with it. Taken out of the car or connected anew, the next check reads the car in hand.
  const forgetConfiguration = ccf.forget;
  useEffect(() => {
    if (!adapterReady || connectorVoltage.noBattery) forgetConfiguration();
  }, [adapterReady, connectorVoltage.noBattery, forgetConfiguration]);
  const [selectedModule, setSelectedModule] = useState<string | null>(null);
  const setModuleReadTarget = moduleRead.setEcuFamily;
  const forgetSilentBuses = check.forget;
  const forgetBehindGateway = behindGateway.forget;
  const forgetClear = service.forget;
  const forgetRun = routine.forget;
  const selectModule = useCallback((ecuFamily: string) => {
    setSelectedModule(ecuFamily);
  }, []);
  useEffect(() => {
    // The read panel always targets the selected module.
    setModuleReadTarget(selectedModule ?? "");
  }, [selectedModule, setModuleReadTarget]);

  useEffect(() => {
    recordResult(moduleRead.snapshot);
  }, [moduleRead.snapshot, recordResult]);
  useEffect(() => {
    // A new survey answers for a different description; old reads do not
    // carry over. A selection is kept when the module is still in the
    // survey — this effect may run after a click that made it.
    const families = new Set((library.survey?.modules ?? []).map((module) => module.ecuFamily));
    setResults({});
    setCodeReads({});
    forgetSilentBuses();
    forgetBehindGateway();
    forgetClear();
    forgetRun();
    setSelectedModule((current) => (current !== null && families.has(current) ? current : null));
  }, [forgetBehindGateway, forgetClear, forgetRun, forgetSilentBuses, library.survey]);

  // Every recorded capture or read changes what the session report holds, its
  // own copy on the disk with it. A read of many steps is recorded when it
  // ends, so it is counted then. Until 2026-12-19 only the first three were
  // counted: after a battery read alone the report said that nothing had been
  // read, and offered neither its file nor its document.
  const refreshSession = session.refresh;
  const obdOver = standardObd.busy ? null : recorded(standardObd.snapshot);
  const liveOver = recorded(liveRead.snapshot);
  const mileageOver = recorded(mileage.snapshot);
  const passportOver = recorded(passport.snapshot);
  const ccfOver = recorded(ccf.snapshot);
  const batteryOver = recorded(battery.snapshot);
  // The configuration may say of a battery read before it that the car has no
  // sensor to measure it with (ADR-0030, amended 2026-12-26).
  const refreshBattery = battery.refresh;
  useEffect(() => {
    if (ccfOver !== null) void refreshBattery();
  }, [ccfOver, refreshBattery]);
  useEffect(() => {
    void refreshSession();
  }, [
    refreshSession,
    capture.snapshot,
    results,
    diagnostic.snapshot,
    obdOver,
    liveOver,
    mileageOver,
    passportOver,
    ccfOver,
    batteryOver,
  ]);

  const steps = useSame(sessionSteps({
    adapterReady,
    libraryLoaded: library.library.state === "LOADED",
    vehicleDescribed:
      library.vehicle.vehicleProgram.trim() !== "" &&
      (library.catalogue.programmes.length === 0 || library.vehicle.yearBreakpoint !== null),
    surveyed: library.survey !== null,
    captures: session.snapshot.captures,
    moduleReads: session.snapshot.moduleReads,
    liveReadRuns: session.snapshot.liveReadRuns,
    reportAvailable: session.snapshot.reportAvailable,
    bench,
    serviceMode: service.on,
    serviceOperations:
      session.snapshot.dtcClears + session.snapshot.routineRuns + session.snapshot.subNetworkReads,
    autosavedPath: session.autosavedPath,
  }));
  const demoPreview = browserDemoEnabled();
  // The rail's voltage, from whichever read last brought one (ADR-0030,
  // 2026-09-19): the key on the plate shows it, and the precondition line
  // stands on it.
  const voltage = useSame(latestVoltage({
    battery: battery.snapshot,
    obdValues: standardObd.values,
    obdAtMs: standardObd.valuesAtMs,
    obdRouteValidation: standardObd.snapshot.routeValidation,
    live: liveRead.snapshot,
    liveStartedAtMs: liveRead.startedAtMs,
    adapter: connectorVoltage.reading,
  }));
  const batteryNotice = batteryPreconditionText(
    voltage,
    battery.snapshot.sddLowVoltageMaxMv,
    Date.now(),
  );
  // The card is offered when there is something to read it with and a car
  // to read it from; the reason is said rather than the button hidden.
  const batteryDisabledReason = !adapterReady
    ? t("Connect the adapter first.")
    : library.vehicle.vehicleProgram.trim() === ""
      ? t("Choose the vehicle first.")
      : null;
  const railVehicle = useSame<RailVehicle | null>((() => {
    const programme = library.vehicle.vehicleProgram.trim();
    if (programme === "") return null;
    const entry = library.catalogue.programmes.find((candidate) => candidate.program === programme);
    const marker = entry?.markers.find((candidate) => candidate.marker === library.vehicle.yearBreakpoint);
    const model = library.vinDecode?.valid
      ? library.vinDecode.attributes.find((attribute) => /model/i.test(attribute.name))?.value
      : undefined;
    const details = [
      marker ? markerLabel(marker) : library.vehicle.modelYear !== null ? String(library.vehicle.modelYear) : null,
    ].filter((detail): detail is string => detail !== null && detail !== undefined && detail !== "");
    const decoded = library.vinDecode?.valid ? library.vinDecode.attributes : [];
    const body = bodyFor(programme, decoded);
    const image = vehicleImageUrl(programme, library.vehicle.modelYear, body);
    const { powertrain, variant, yearBreakpoint } = library.vehicle;
    const engine =
      powertrain === null || powertrain.trim() === ""
        ? null
        : {
            name: [powertrain, variant].filter(Boolean).join(" · "),
            image: engineImageUrl(programme, yearBreakpoint, powertrain, variant, decoded),
          };
    return { title: model ? `${model} · ${programme}` : programme, details, body, image, engine };
  })());
  // With its tests and resets as the car's configuration settled them, once
  // it was read (ADR-0036, 2026-12-19).
  const selected = useSame(
    asConfigured(
      surveyModules.find((module) => module.ecuFamily === selectedModule) ?? null,
      library.survey,
      ccf.snapshot.routines,
    ),
  );
  const checkable = useMemo(
    () =>
      checkableModules(
        lanes(surveyModules).flatMap((lane) => lane.modules),
        check.includeHypothesis,
      ),
    [check.includeHypothesis, surveyModules],
  );
  // Its options are said in words, so it belongs to the language as well.
  const { missing } = useMemo(
    () => ({ language, missing: missingDetail(library.survey, library.catalogue) }),
    [language, library.catalogue, library.survey],
  );
  const configuration = useSame(
    selected !== null
      ? configurationWord(selected.ecuFamily, ccf.snapshot.presence, ccf.snapshot.readings)
      : undefined,
  );
  const odometer = useSame(
    mileage.snapshot.highest === null
      ? null
      : { value: mileage.snapshot.highest, unit: mileage.snapshot.unit },
  );
  const readingModule =
    check.current ?? behindGateway.snapshot.current ?? (moduleRead.busy ? selectedModule : null);
  const readThrough = selectedModule !== null ? behindGateway.rows[selectedModule] : undefined;

  // The bench says itself on this badge, the scenario in a circle, and on the
  // plate over the work: in words, as the digital model of DX does, and not by
  // a ground of its own colour (the owner, 2026-12-20).
  const benchScenario = controller.snapshot.benchScenario ?? BENCH_SCENARIO_DEFAULT;
  const adapterPill = bench ? (
    <StatusBadge
      tone="bench"
      mark={{ value: benchScenario, label: t("Scenario {scenario}", { scenario: benchScenario }) }}
    >
      {t("Bench")}
    </StatusBadge>
  ) : controller.snapshot.state === "CONNECTED" && adapterReady ? (
      <StatusBadge tone="positive">{t("Adapter ready")}</StatusBadge>
    ) : controller.snapshot.state === "CONNECTED" ? (
      <StatusBadge tone="pending">{t("Board unverified")}</StatusBadge>
    ) : controller.snapshot.state === "ADAPTER_DETECTED" ? (
      <StatusBadge tone="pending">{t("Adapter found")}</StatusBadge>
    ) : controller.snapshot.state === "CONNECTING" ? (
      // Without this the badge fell through to the grey "no adapter" while a
      // connection was being made, so nothing at the top changed when the
      // person acted (the owner, 2026-09-18).
      <StatusBadge tone="pending">{t("Connecting…")}</StatusBadge>
    ) : controller.snapshot.state === "ERROR" ? (
      <StatusBadge tone="negative">{t("Adapter error")}</StatusBadge>
    ) : (
      <StatusBadge tone="neutral">{t("No adapter")}</StatusBadge>
    );
  /*
   * The badges name the thing and let the dot carry the state. They used to
   * carry whole sentences, and a sentence is a different length in every
   * language: switching to Russian moved the left edge of this row by 205
   * points, 141 of them from the library badge alone (measured 2026-09-18).
   * What the sentence said is said in full by the panel underneath, which is
   * where a person goes for the detail anyway.
   */
  const libraryPill =
    library.library.state === "LOADED" || library.library.state === "PARTIALLY_LOADED" ? (
      <StatusBadge tone="positive">{t("Library")}</StatusBadge>
    ) : library.library.state === "FAILED" ? (
      <StatusBadge tone="negative">{t("Library: failed")}</StatusBadge>
    ) : (
      <StatusBadge tone="neutral">{t("Library: built-in")}</StatusBadge>
    );

  const shellRef = useRef<HTMLDivElement>(null);
  usePinnedFrame(shellRef);
  useGlide(shellRef);
  useEffect(() => startFrame(), []);

  // Nothing new begins while something is under way (ADR-0036, amended 2026-12-22): a new session
  // would drop the record of what runs, and leave a routine's module in it.
  const underWay =
    check.progress !== null ||
    liveRead.running ||
    capture.busy ||
    behindGateway.inUse ||
    mileage.running ||
    passport.running ||
    ccf.running ||
    battery.running ||
    moduleRead.busy ||
    standardObd.busy ||
    service.clearing ||
    routine.busy ||
    routine.running;

  return (
    <LanguageContext.Provider value={language}>
    <WordsContext.Provider value={`${namesLoaded} ${helpLanguage}`}>
    <div ref={shellRef} className="app-shell" lang={language}>
      {/* The frame of ProwlOne DX (ADR-0047, amended 2026-12-20): the column
          with the name, the steps and the car, the bar with the session and
          its state, what is said over the whole work, and the work itself. */}
      <aside className="app-side">
        <div className="brand">
          <img className="brand-emblem" src={emblem} width={52} height={52} alt="" />
          <div className="brand-name">
            {/* The name and the family's line (ADR-0047, 4) are lettered as in
                the other two applications and say nothing of the state: the
                blinking was taken out of them (the owner, 2026-12-20). */}
            <h1>ProwlOne</h1>
            <p className="brand-tagline">Engineered to discover</p>
          </div>
        </div>
        <SessionPanel
          steps={steps}
          onJump={(stepId) =>
            stepId === "live" ? showPanel(LIVE_READINGS_HEADING) : jumpTo(sectionOf(stepId).id)
          }
          vehicle={railVehicle}
        />
        <div className="side-foot">
          <button
            className="button button--secondary"
            type="button"
            disabled={underWay}
            title={underWay ? t("Something is running; a new session waits for its end.") : undefined}
            onClick={() => void beginNewSession()}
          >
            {t("New session")}
          </button>
          <p className="side-print">
            <span className="side-print__words">{t("Independent diagnostic interface")} · </span>
            <span className="app-build" title={t("Build: quote it when you report")}>
              {`${__APP_VERSION__} · ${__BUILD_SHA__}`}
            </span>
          </p>
        </div>
      </aside>
      <header className="app-header">
        <div className="app-bar">
          <div className="session-title">
            <p className="session-title__name">{t("Diagnostic session")}</p>
            <p className="session-title__car">
              {railVehicle === null
                ? t("The car is not chosen yet")
                : [railVehicle.title, ...railVehicle.details, railVehicle.engine?.name]
                    .filter((part) => part !== undefined)
                    .join(" · ")}
            </p>
          </div>
          {/* The state stands at the right edge, and what varies in length with
              the language stands first: the keys after it keep their place
              whatever is written before them (the owner, 2026-09-18). */}
          <div className="session-state">
            {adapterPill}
            {libraryPill}
            <BatteryCard
              snapshot={battery.snapshot}
              busy={battery.busy}
              running={battery.running}
              onRead={() => void battery.start()}
              onStop={() => void battery.stop()}
              disabledReason={batteryDisabledReason}
              volts={voltage}
              offScale={connectorVoltage.offScale}
              noBattery={connectorVoltage.noBattery}
            />
            {/* The service mode (ADR-0036): one switch for the session, behind
                one consent; while it is on the switch itself is red - no bands
                (the owner, 2026-09-18). */}
            <button
              className={`button ${service.on ? "button--service" : "button--secondary"}`}
              type="button"
              aria-pressed={service.on}
              disabled={service.switching}
              onClick={() => {
                if (service.on) void service.turnOff();
                else service.askToTurnOn();
              }}
            >
              {t("Service mode")}
            </button>
            {/* Three marks milled into one plate, and a disc of glass that
                slides to the one in use — the operating system's own list has
                no place on an instrument (2026-09-13). */}
            <div className="session-tools">
              <DaySwitch />
              <div
                className="language-switch"
                role="group"
                aria-label={t("Language")}
                data-language={language}
              >
                <span className="language-switch__puck" aria-hidden="true" />
                {languages.map((entry) => (
                  <button
                    key={entry.id}
                    type="button"
                    className="language-switch__mark"
                    aria-pressed={language === entry.id}
                    aria-label={entry.label}
                    title={entry.label}
                    onClick={() => chooseLanguage(entry.id)}
                  >
                    {entry.short}
                  </button>
                ))}
              </div>
            </div>
          </div>
        </div>
      </header>
      <div className="app-notes">
        {demoPreview ? (
          <p className="page-note" role="status">
            <strong>{t("Simulator UI preview")}</strong>
            {` — ${t("Development preview only — no Mongoose or vehicle communication.")}`}
          </p>
        ) : null}
        {bench ? (
          <p className="page-note">
            <strong>{t("Bench")}</strong>
            {t(" — not your car · scenario {scenario}", { scenario: benchScenario })}
          </p>
        ) : null}
        {/* The session's precondition, when the last battery read is in
            SDD's low band (ADR-0030, 2026-09-19). One sentence, no block. */}
        <BatteryPrecondition reading={voltage} sddLowVoltageMaxMv={battery.snapshot.sddLowVoltageMaxMv} />
      </div>
      {service.consentOpen ? (
        <ConfirmDialog
          title={t("Service mode")}
          confirmLabel={t("Turn the service mode on")}
          cancelLabel={t("Cancel")}
          busy={service.switching}
          onConfirm={() => void service.acceptConsent()}
          onCancel={service.declineConsent}
        >
          <p>
            {t(
              "Service mode lets this application change what a module holds: clear its fault codes, run its routines, drive its outputs, change its adaptations.",
            )}
          </p>
          <p>
            {t(
              "Each operation will ask you again, one at a time, and is written into the session report with what it changed. This application undoes nothing by itself.",
            )}
          </p>
          <p>
            {t(
              "The car stands still, the ignition is on and the engine is off unless a procedure says otherwise.",
            )}
          </p>
          <p>
            <strong>{t("What follows is your decision for the car in front of you.")}</strong>
          </p>
        </ConfirmDialog>
      ) : null}
      {ended !== null ? (
        <ReadEnded ended={ended} onShow={showEnded} onClose={() => setEnded(null)} />
      ) : null}
      <main className="flow-body">
          {sections.map((section) => {
            const state = sectionState(steps, section.steps);
            const numbers = stepNumbers(steps, section.steps);
            const heading = (
              <header className="flow-section-heading">
                <p className="eyebrow">
                  {section.steps.length > 1
                    ? t("Steps {list}", { list: numbers })
                    : t("Step {list}", { list: numbers })}
                </p>
                <h2 id={`section-${section.id}-title`}>{t(section.title)}</h2>
                <StatusBadge
                  tone={state === "done" ? "positive" : state === "next" ? "pending" : "neutral"}
                >
                  {t(stepLabel[state])}
                </StatusBadge>
              </header>
            );
            return (
              <section
                key={section.id}
                id={`section-${section.id}`}
                className={`flow-section flow-section--${state}`}
                aria-labelledby={`section-${section.id}-title`}
              >
                {heading}
                {section.id === "prepare" ? (
                  <div className="flow-two-up">
                    <AdapterPanel
                      snapshot={controller.snapshot}
                      pending={controller.pending}
                      surveying={library.surveying}
                      selectedPort={controller.selectedPort}
                      onSelectPort={controller.setSelectedPort}
                      onDetect={() => void controller.refresh()}
                      onConnect={() => {
                        void connectAdapter().catch((error: unknown) => {
                          controller.reportRefusal(
                            t("The adapter could not be connected."),
                            error instanceof Error ? error.message : String(error),
                          );
                        });
                      }}
                      onConnectBench={(scenario) => {
                        void connectBench(scenario).catch((error: unknown) => {
                          controller.reportRefusal(
                            t("The bench could not be connected."),
                            error instanceof Error ? error.message : String(error),
                          );
                        });
                      }}
                      onDisconnect={() => void controller.disconnect()}
                    />
                    <LibraryPanel
                      snapshot={library.library}
                      directory={library.directory}
                      busy={library.busy}
                      restoring={library.restoring}
                      onDirectoryChange={library.setDirectory}
                      onChooseLibrary={
                        hasTauriRuntime() ? () => void library.chooseLibrary() : undefined
                      }
                      onLoad={() => void library.load()}
                    />
                  </div>
                ) : null}
                {section.id === "vehicle" ? (
                  <div className="flow-vehicle">
                    <VehicleCard
                      vehicle={library.vehicle}
                      catalogue={library.catalogue}
                      survey={library.survey}
                      busy={library.surveying}
                      libraryReady={library.library.state !== "FAILED"}
                      vin={library.vin}
                      vinDecode={library.vinDecode}
                      decodingVin={library.decodingVin}
                      onVinChange={library.setVin}
                      onDecodeVin={() => void library.decodeVin()}
                      onVehicleChange={library.describe}
                      onSurvey={() => void library.runSurvey()}
                    />
                  </div>
                ) : null}
                {section.id === "network" ? (
                  <div className="cockpit" aria-label="Vehicle cockpit">
                    <NetworkMap
                      survey={library.survey}
                      missing={missing}
                      onDescribe={library.describe}
                      results={mapResults}
                      readingModule={readingModule}
                      selected={selectedModule}
                      adapterReady={adapterReady}
                      checking={check.progress}
                      checkable={checkable.length}
                      includeHypothesis={check.includeHypothesis}
                      silentBuses={check.silent}
                      cableLost={check.cableLost}
                      onSelect={selectModule}
                      onCheckAll={() => void checkAll(checkable)}
                      onCancelCheck={check.stop}
                      onIncludeHypothesisChange={check.setIncludeHypothesis}
                      mileageRunning={mileage.running}
                      mileageBusy={mileage.busy}
                      onReadMileage={() => {
                        mileageEnd.begin();
                        void mileage.start();
                      }}
                      onStopMileage={() => {
                        mileageEnd.stop();
                        void mileage.stop();
                      }}
                      passportRunning={passport.running}
                      passportBusy={passport.busy}
                      onReadPassports={() => {
                        passportEnd.begin();
                        void passport.start();
                      }}
                      onStopPassports={() => {
                        passportEnd.stop();
                        void passport.stop();
                      }}
                      ccfRunning={ccf.running}
                      ccfBusy={ccf.busy}
                      onReadCcf={() => {
                        ccfEnd.begin();
                        void ccf.start();
                      }}
                      onStopCcf={() => {
                        ccfEnd.stop();
                        void ccf.stop();
                      }}
                      onShowLiveReadings={() => showPanel(LIVE_READINGS_HEADING)}
                      presence={ccf.snapshot.presence}
                      ccfReadings={ccf.snapshot.readings}
                      behindGateway={behindGateway.snapshot}
                      throughGateway={behindGateway.rows}
                      gatewayInUse={behindGateway.inUse}
                      adapterBusy={
                        mileage.running ||
                        passport.running ||
                        ccf.running ||
                        battery.running ||
                        capture.busy ||
                        moduleRead.busy ||
                        standardObd.busy ||
                        service.clearing ||
                        routine.busy ||
                        routine.running
                      }
                      serviceMode={service.on}
                      serviceConsentOpen={service.consentOpen}
                      onAskServiceMode={service.askToTurnOn}
                      onReadBehindGateway={(subNetwork) => void behindGateway.start(subNetwork)}
                      onStopBehindGateway={() => void behindGateway.stop()}
                    />
                    {/* What the check found, in one place: the codes used to
                        live only inside whichever module was clicked, so a
                        check that found two dozen looked like one that found
                        none (the owner, 2026-09-18). */}
                    <FaultSummary
                      results={codeReads}
                      modules={surveyModules}
                      throughGateway={behindGateway.rows}
                      onSelect={selectModule}
                      shown={faultsShown}
                      serviceMode={service.on}
                      adapterReady={adapterReady}
                      clearing={service.clearing || behindGateway.inUse || routine.busy || routine.running}
                      sequence={service.sequence}
                      batteryNotice={batteryNotice}
                      onClearAll={(families) =>
                        void service.clearMany(families.map((ecuFamily) => ({ ecuFamily, link: linkOf(ecuFamily) })))
                      }
                    />
                    <ModuleDetails
                      module={selected}
                      vehicle={library.vehicle}
                      outcome={selected !== null ? results[selected.ecuFamily] : undefined}
                      codes={selected !== null ? codeReads[selected.ecuFamily] : undefined}
                      configuration={configuration}
                      throughGateway={readThrough}
                      gatewayInUse={behindGateway.inUse}
                      kind={moduleRead.kind}
                      identifier={moduleRead.identifier}
                      adapterReady={adapterReady}
                      busy={moduleRead.busy || check.current === selectedModule}
                      saving={moduleRead.saving}
                      bench={bench}
                      onKindChange={moduleRead.setKind}
                      onIdentifierChange={moduleRead.setIdentifier}
                      onRead={() => void moduleRead.read()}
                      onSaveReport={() => void moduleRead.saveReport()}
                      serviceMode={service.on}
                      batteryNotice={batteryNotice}
                      clear={service.clear}
                      clearing={service.clearing}
                      onClearCodes={(ecuFamily) => void service.clearCodes(ecuFamily, linkOf(ecuFamily))}
                      routineRun={routine.snapshot}
                      routineBusy={routine.busy}
                      onRunTest={(ecuFamily, testId) => void routine.start(ecuFamily, testId, null, linkOf(ecuFamily))}
                      onRunReset={(ecuFamily, identifier) =>
                        void routine.start(ecuFamily, "", identifier, linkOf(ecuFamily))
                      }
                      onStopTest={() => void routine.stop()}
                    />
                  </div>
                ) : null}
                {section.id === "network" ? (
                  <BatteryPanel
                    now={now}
                    snapshot={battery.snapshot}
                    running={battery.running}
                    adapterReady={adapterReady}
                    surveyed={library.survey !== null}
                    bench={bench}
                  />
                ) : null}
                {section.id === "network" ? (
                  <MileagePanel
                    snapshot={mileage.snapshot}
                    running={mileage.running}
                    adapterReady={adapterReady}
                    surveyed={library.survey !== null}
                    bench={bench}
                  />
                ) : null}
                {section.id === "network" ? (
                  <PassportPanel
                    shown={listsAsked["passport-title"]}
                    snapshot={passport.snapshot}
                    running={passport.running}
                    adapterReady={adapterReady}
                    surveyed={library.survey !== null}
                    bench={bench}
                  />
                ) : null}
                {section.id === "network" ? (
                  <CcfPanel
                    shown={listsAsked["ccf-title"]}
                    snapshot={ccf.snapshot}
                    running={ccf.running}
                    adapterReady={adapterReady}
                    surveyed={library.survey !== null}
                    bench={bench}
                  />
                ) : null}
                {section.id === "network" ? (
                  <LiveReadPanel
                    snapshot={liveRead.snapshot}
                    set={liveRead.set}
                    modules={surveyModules}
                    generic={library.generic}
                    running={liveRead.running}
                    busy={liveRead.busy}
                    adapterReady={adapterReady}
                    bench={bench}
                    onToggle={liveRead.toggle}
                    onChoose={liveRead.choose}
                    onClearSet={liveRead.clearSet}
                    onStart={() => void liveRead.start()}
                    onStop={() => void liveRead.stop()}
                    onSaveCsv={() => void liveRead.saveCsv()}
                    saved={liveRead.saved}
                    odometer={odometer}
                  />
                ) : null}
                {section.id === "listen" ? (
                  <div className="flow-two-up">
                    <CapturePanel
                      snapshot={capture.snapshot}
                      routeId={capture.routeId}
                      seconds={capture.seconds}
                      adapterReady={adapterReady}
                      busy={capture.busy}
                      saving={capture.saving}
                      bench={bench}
                      onRouteChange={capture.setRouteId}
                      onSecondsChange={capture.setSeconds}
                      onListen={() => void capture.listen()}
                      onSave={() => void capture.save()}
                    />
                    <DiagnosticPanel
                      snapshot={diagnostic.snapshot}
                      adapterReady={adapterReady}
                      saving={diagnostic.saving}
                      bench={bench}
                      onRead={() => void diagnostic.read()}
                      onSaveReport={() => void diagnostic.saveReport()}
                    />
                  </div>
                ) : null}
                {section.id === "listen" ? (
                  <StandardObdPanel
                    vehicle={library.vehicle}
                    snapshot={standardObd.snapshot}
                    values={standardObd.values}
                    frameValues={standardObd.frameValues}
                    monitors={standardObd.monitors}
                    information={standardObd.information}
                    busy={standardObd.busy}
                    adapterReady={adapterReady}
                    responder={standardObd.responder}
                    bench={bench}
                    onResponderChange={standardObd.setResponder}
                    onRead={(kind, items) => void standardObd.read(kind, items)}
                    onReadEverything={() => void standardObd.readEverything()}
                    onReadFreezeFrame={() => void standardObd.readFreezeFrame()}
                    onReadMonitors={() => void standardObd.readMonitors()}
                    onReadVehicleInformation={() => void standardObd.readVehicleInformation()}
                    onClear={standardObd.clear}
                  />
                ) : null}
                {section.id === "report" ? (
                  <ReportPanel
                    snapshot={session.snapshot}
                    error={session.error}
                    saving={session.saving}
                    bench={bench}
                    preview={session.preview}
                    onSave={() => void session.save()}
                    onPreview={() => void session.showPreview()}
                    onHidePreview={session.hidePreview}
                    document={session.document}
                    mask={session.mask}
                    onMaskChange={(masked) => void session.setMasked(masked)}
                    onShowDocument={() => void session.showDocument()}
                    onHideDocument={session.hideDocument}
                    onPrint={() => void session.print()}
                    onSaveDocument={() => void session.saveDocument()}
                    savedPath={session.savedPath}
                    onReveal={() => void session.reveal()}
                    autosavedPath={session.autosavedPath}
                    onRevealAutosaved={() => void session.revealAutosaved()}
                  />
                ) : null}
              </section>
            );
          })}
        <footer className="app-footer">
        <div className="app-footer__row">
        <span>
          {bench
            ? t("Bench: virtual vehicle from the library; every value is synthetic.")
            : controller.snapshot.state === "CONNECTED"
            ? t("Adapter connected and board communication verified.")
            : controller.snapshot.state === "ADAPTER_DETECTED"
              ? t("Adapter detected.")
              : controller.snapshot.state === "ERROR"
                ? controller.snapshot.error?.message
                : t("Adapter not detected.")}
        </span>
        <span>{t("Live vehicle status: not yet externally validated.")}</span>
        </div>
        {/* Cut into the foot of the plate, as such a line is on any
            instrument: who made it, under what licence, and whose marks are
            named on it (2026-09-13). */}
        <div className="app-footer__row app-footer__legal">
          <span>{t("© 2026 Oleg-mk · AGPL-3.0 · written with Claude (Anthropic)")}</span>
          <span>{t("macOS and Windows, native on Apple silicon, Intel and x86 — connect it and read; the adapter needs no driver of its own.")}</span>
          <span>
            {t(
              "Independent software. Jaguar, Land Rover, Range Rover and SDD are trademarks of Jaguar Land Rover Limited; this application is not affiliated with or endorsed by it.",
            )}
          </span>
        </div>
        </footer>
      </main>
    </div>
    </WordsContext.Provider>
    </LanguageContext.Provider>
  );
}
