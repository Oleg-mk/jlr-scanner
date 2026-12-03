import { invoke } from "@tauri-apps/api/core";
import { browserDemoState } from "./browserDemoState";
import { saveTextFile } from "./files";
import { t } from "./i18n";

export interface SessionReportSnapshot {
  captures: number;
  moduleReads: number;
  calibrationReads: number;
  /** Legislated OBD-II reads (ADR-0022, decision 7). */
  standardObdReads: number;
  /** Live read runs, each recorded whole with its series (ADR-0022). */
  liveReadRuns: number;
  /** Mileage surveys, each recorded whole (ADR-0024). */
  mileageSurveys: number;
  /** Module passports, each recorded whole (ADR-0027). */
  modulePassports: number;
  /** Configuration reads, each recorded whole (ADR-0028). */
  ccfReads: number;
  /** Battery readings, each recorded whole (ADR-0030). */
  batteryReads: number;
  /** Clears of fault codes, each recorded with what it erased (ADR-0036). */
  dtcClears: number;
  /** Runs of a routine - the self tests - each recorded whole (ADR-0036, step 2). */
  routineRuns: number;
  /** Whether the service mode is on for this session (ADR-0036). */
  serviceMode: boolean;
  reportAvailable: boolean;
  /** "bench" or "real" once the session holds records of either kind (ADR-0020). */
  mode: "bench" | "real" | null;
}

export interface SessionReportClient {
  getState(): Promise<SessionReportSnapshot>;
  getReportJson(): Promise<string>;
  /**
   * Ask the shell to write the session's own copy of the report, no
   * dialog; resolves to the path, or null where nothing is written (an
   * empty session, the bench, the browser preview).
   */
  autosave?(): Promise<string | null>;
}

export const createSessionReportSnapshot = (): SessionReportSnapshot => ({
  captures: 0,
  moduleReads: 0,
  calibrationReads: 0,
  standardObdReads: 0,
  liveReadRuns: 0,
  mileageSurveys: 0,
  modulePassports: 0,
  ccfReads: 0,
  batteryReads: 0,
  dtcClears: 0,
  routineRuns: 0,
  serviceMode: false,
  reportAvailable: false,
  mode: null,
});

class TauriSessionReportClient implements SessionReportClient {
  getState() {
    return invoke<SessionReportSnapshot>("get_session_report_state");
  }

  getReportJson() {
    return invoke<string>("get_session_report_json");
  }

  autosave() {
    return invoke<string | null>("autosave_session_report");
  }
}

/** The browser preview records nothing, so there is never a report to save. */
class BrowserSessionReportClient implements SessionReportClient {
  getState(): Promise<SessionReportSnapshot> {
    // The one thing the preview's session knows: whether the service mode
    // is on, as the preview's service client set it.
    return Promise.resolve({ ...createSessionReportSnapshot(), serviceMode: browserDemoState.serviceMode });
  }

  getReportJson(): Promise<string> {
    return Promise.reject(new Error("Saving a session report needs the desktop application."));
  }
}

function hasTauriRuntime() {
  return (
    typeof window !== "undefined" &&
    "__TAURI_INTERNALS__" in (window as Window & { __TAURI_INTERNALS__?: unknown })
  );
}

export const defaultSessionReportClient: SessionReportClient = hasTauriRuntime()
  ? new TauriSessionReportClient()
  : new BrowserSessionReportClient();

/** Save the session report where the user chooses; resolves to the path, or null when cancelled. */
export function saveSessionReportFile(json: string) {
  const parsed = JSON.parse(json) as { saved_unix_ms?: number };
  const stamp = parsed.saved_unix_ms ?? Date.now();
  return saveTextFile(`prowlone-session-${stamp}.json`, json);
}

export type SessionStepState = "done" | "next" | "todo";

export interface SessionStep {
  id: string;
  title: string;
  hint: string;
  state: SessionStepState;
  optional: boolean;
}

export interface SessionProgress {
  adapterReady: boolean;
  libraryLoaded: boolean;
  vehicleDescribed: boolean;
  surveyed: boolean;
  captures: number;
  moduleReads: number;
  reportAvailable: boolean;
  /** On the bench the last step is a look at the report, not a file. */
  bench?: boolean;
  /**
   * The service mode (ADR-0036) is on: the operations of stage 2 are a
   * step of their own, after the read, so the flow says where they are.
   */
  serviceMode?: boolean;
  /** Clears and routine runs recorded so far. */
  serviceOperations?: number;
  /** Where the shell last wrote the session's own copy, once it has. */
  autosavedPath?: string | null;
}

/**
 * The session as one ordered flow. A step is `done` when its evidence exists,
 * `next` when it is the first required step still open, `todo` otherwise.
 * Optional steps never block the flow; the order is the order the panels
 * appear in.
 */
export function sessionSteps(progress: SessionProgress): SessionStep[] {
  const steps: Array<Omit<SessionStep, "state"> & { done: boolean }> = [];
  const push = (step: Omit<SessionStep, "state"> & { done: boolean }) => steps.push(step);
  push({
    id: "adapter",
    title: t("Connect the adapter"),
    hint: t("Detect the MongoosePro JLR and verify board communication."),
    optional: false,
    done: progress.adapterReady,
  });
  push({
    id: "library",
    title: t("Load the data library"),
    hint: t("The exported library folder given to you with the application."),
    optional: false,
    done: progress.libraryLoaded,
  });
  push({
    id: "vehicle",
    title: t("Choose the vehicle"),
    hint: t("Programme and model years from the library; engine if known."),
    optional: false,
    done: progress.vehicleDescribed,
  });
  push({
    id: "survey",
    title: t("Survey the modules"),
    hint: t("Nothing is transmitted; every module is listed with its reach."),
    optional: false,
    done: progress.surveyed,
  });
  push({
    id: "capture",
    title: t("Listen to a bus"),
    hint: t("Optional, zero-risk first contact: the adapter only listens."),
    optional: true,
    done: progress.captures > 0,
  });
  push({
    id: "read",
    title: t("Read a module"),
    hint: t("Fault codes or one identifier from a reachable module."),
    optional: false,
    done: progress.moduleReads > 0,
  });
  if (progress.serviceMode) {
    push({
      id: "service",
      title: t("Run a service operation"),
      hint: t("Pick the module and read its codes: the clear and its self tests appear under them."),
      optional: false,
      done: (progress.serviceOperations ?? 0) > 0,
    });
  }
  const autosaved = (progress.autosavedPath ?? null) !== null;
  push({
    id: "save",
    title: progress.bench ? t("Review the report on screen") : t("Save the session report"),
    hint: progress.bench
      ? t("Bench: the report is shown on screen, never saved.")
      : autosaved
        ? t("Saved by itself after every operation; press to save a copy where you choose.")
        : t("One file with everything recorded, for the tester programme."),
    optional: false,
    done: autosaved,
  });

  let nextAssigned = false;
  return steps.map(({ done, ...step }) => {
    let state: SessionStepState = done ? "done" : "todo";
    if (!done && !step.optional && !nextAssigned) {
      state = "next";
      nextAssigned = true;
    }
    if (step.id === "save" && !progress.reportAvailable && state === "next") {
      state = "todo";
    }
    return { ...step, state };
  });
}
