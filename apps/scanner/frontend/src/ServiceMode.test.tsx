import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { createBatterySnapshot, type BatteryClient, type BatteryReadSnapshot } from "./battery";
import { afterEach, describe, expect, it } from "vitest";
import { App } from "./App";
import {
  createRoutineRunSnapshot,
  type RoutineRunClient,
  type RoutineRunRequest,
  type RoutineRunSnapshot,
} from "./routineRun";
import { LANGUAGE_STORAGE_KEY, setCurrentLanguage } from "./i18n";
import { createBenchSnapshot, type AdapterClient, type AdapterSnapshot } from "./adapter";
import {
  createDiagnosticSnapshot,
  type DiagnosticClient,
  type DiagnosticSnapshot,
} from "./diagnostic";
import {
  createLibrarySnapshot,
  type LibraryClient,
  type LibrarySnapshot,
  type ModuleSurveyEntry,
  type VehicleCatalogueSnapshot,
  type VehicleDescription,
  type VehicleSurveySnapshot,
  type VinDecodeSnapshot,
} from "./library";
import {
  createModuleReadSnapshot,
  type DtcSummary,
  type ModuleReadClient,
  type ModuleReadRequest,
  type ModuleReadSnapshot,
} from "./moduleRead";
import {
  createDtcClearSnapshot,
  type DtcClearRequest,
  type DtcClearSnapshot,
  type ServiceClient,
} from "./serviceMode";
import {
  createSessionReportSnapshot,
  type SessionReportClient,
  type SessionReportSnapshot,
} from "./sessionReport";

/**
 * The service mode and the first operation behind it (ADR-0036): off until
 * the person consents, on for the session with a band saying so, the clear
 * offered only under a module's fault codes once they were read, one
 * question before it, and what the module answered shown afterwards.
 */

class BenchAdapterClient implements AdapterClient {
  getState(): Promise<AdapterSnapshot> {
    return Promise.resolve(createBenchSnapshot(1));
  }
  discover() {
    return this.getState();
  }
  connect() {
    return this.getState();
  }
  connectBench() {
    return this.getState();
  }
  disconnect() {
    return this.getState();
  }
}

class IdleDiagnosticClient implements DiagnosticClient {
  getState(): Promise<DiagnosticSnapshot> {
    return Promise.resolve({ ...createDiagnosticSnapshot(), state: "READY" });
  }
  readCalibrationIdentification(): Promise<DiagnosticSnapshot> {
    return Promise.resolve(createDiagnosticSnapshot());
  }
  getReportJson(): Promise<string> {
    return Promise.resolve("{}");
  }
}

const surveyed: ModuleSurveyEntry[] = [
  {
    ecuFamily: "PCM",
    name: null,
    names: {},
    applicability: "APPLICABLE",
    logicalNetwork: "CAN_HS",
    requestId: "0x7E0",
    responseId: "0x7E8",
    backendRoute: "hs-can",
    pins: "6/14",
    bitrateBps: 500_000,
    protocol: "ISO14229",
    routeValidation: "SOURCE_BACKED",
    identifierRead: { status: "REACHABLE", reasons: [] },
    dtcRead: { status: "REACHABLE", reasons: [] },
    readableIdentifiers: [{ identifier: "0x1945", parameters: ["Synthetic module-scoped value"] }],
    selfTests: [
      {
        testId: "202",
        name: "ODST_0202_PCM_HLP",
        timeMs: 3000,
        timeoutMs: 5000,
        description: ["Make sure the ignition is switched on."],
        descriptionTexts: {},
        modelYears: [],
        run: { session: "03", timeMs: 3000, startOption: null, results: "completion" },
        safetyClass: "SERVICE_ROUTINE",
      },
    ],
    acceptedOperations: [
      {
        kind: "ROUTINE",
        identifier: "0x0202",
        name: "Self Test",
        service: "0x31",
        sessions: ["03"],
        security: null,
        maxRunTime: null,
        restartWhileRunning: null,
        safetyClass: "SERVICE_ROUTINE",
      },
      // A reset of the reviewed table (ADR-0036, 2026-11-28), marked by the
      // survey; and one the table does not cover, listed as before.
      {
        kind: "ROUTINE",
        identifier: "0x0406",
        name: "Clear adaption values",
        service: "0x31",
        sessions: ["03"],
        security: null,
        maxRunTime: null,
        restartWhileRunning: "no",
        safetyClass: "SERVICE_ROUTINE",
        runnable: "LEARNED_VALUES",
        run: {
          session: "03",
          timeMs: 5000,
          startOption: "00",
          results: null,
          before: ["IGNITION_ON"],
          after: ["IGNITION_OFF", "CLEAR_CODES"],
          occasions: ["INJECTION_PARTS_REPLACED"],
        },
      },
      {
        kind: "ROUTINE",
        identifier: "0x0404",
        name: "VIN learn",
        service: "0x31",
        sessions: ["03"],
        security: null,
        maxRunTime: null,
        restartWhileRunning: "no",
        safetyClass: "SERVICE_ROUTINE",
        runnable: null,
      },
    ],
  },
];

/** A second module with codes of its own, for the collective clear. */
const twoSurveyed: ModuleSurveyEntry[] = [
  surveyed[0],
  {
    ...surveyed[0],
    ecuFamily: "TCM",
    requestId: "0x7E1",
    responseId: "0x7E9",
  },
];

class SurveyingLibraryClient implements LibraryClient {
  getGenericIdentifiers() {
    return Promise.resolve([]);
  }
  constructor(private readonly modules: ModuleSurveyEntry[] = surveyed) {}
  getLibrary(): Promise<LibrarySnapshot> {
    return Promise.resolve({ ...createLibrarySnapshot(), state: "LOADED" });
  }
  loadDirectory(): Promise<LibrarySnapshot> {
    return Promise.resolve(createLibrarySnapshot());
  }
  getCatalogue(): Promise<VehicleCatalogueSnapshot> {
    return Promise.resolve({ programmes: [] });
  }
  decodeVin(vin: string): Promise<VinDecodeSnapshot> {
    return Promise.resolve({
      vin,
      valid: vin.length === 17,
      message: "No VIN tables in this test.",
      decodeModel: null,
      candidates: [],
      program: null,
      modelYear: null,
      attributes: [],
      tableVersion: null,
    });
  }
  surveyVehicle(vehicle: VehicleDescription): Promise<VehicleSurveySnapshot> {
    return Promise.resolve({
      context: vehicle,
      modules: this.modules,
      reachable: this.modules.length,
      hypothesis: 0,
      unreachable: 0,
      message: `${this.modules.length} module(s) known: ${this.modules.length} reachable over the adapter.`,
    });
  }
}

/** A module that reports two codes, as the bench's PCM does. */
class TwoCodesClient implements ModuleReadClient {
  requests: ModuleReadRequest[] = [];

  getState(): Promise<ModuleReadSnapshot> {
    return Promise.resolve(createModuleReadSnapshot());
  }

  read(request: ModuleReadRequest): Promise<ModuleReadSnapshot> {
    this.requests.push(request);
    if (request.kind === "IDENTIFIER") {
      return Promise.resolve({
        ...createModuleReadSnapshot(),
        state: "SUCCEEDED",
        ecuFamily: request.ecuFamily,
        operation: "Read identifier 0x1945",
        routeId: "hs-can",
        routeValidation: "SYNTHETIC",
        requestHex: "22 19 45",
        responder: "0x7E8",
        rawResponseHex: "62 19 45 1A F8",
        dataHex: "1A F8",
        parameters: [{ name: "Engine speed", raw: 6904, value: "1726", unit: "rpm", state: null, note: null }],
        reportAvailable: true,
        link: 5,
      });
    }
    const dtc = (code: string, description: string) => ({
      code,
      failureType: "00",
      status: "09",
      description,
      descriptionScope: "module",
      failureTypeText: null,
      failureTypeTexts: {},
      descriptionDataTexts: {},
      descriptionTexts: {},
      help: [],
      helpTexts: {},
      helpNote: null,
      helpPending: false,
    });
    return Promise.resolve({
      ...createModuleReadSnapshot(),
      state: "SUCCEEDED",
      ecuFamily: request.ecuFamily,
      operation: "Read fault codes",
      routeId: "hs-can",
      routeValidation: "SYNTHETIC",
      requestHex: "19 02 FF",
      responder: "0x7E8",
      rawResponseHex: "59 02 FF 03 00 00 09 03 01 00 09",
      dataHex: null,
      parameters: [],
      dtcs: [dtc("P0300", "Random misfire detected"), dtc("P0301", "Cylinder 1 misfire detected")],
      negativeResponse: null,
      pendingResponses: 0,
      error: null,
      reportAvailable: true,
      link: 5,
    });
  }

  getReportJson() {
    return Promise.resolve("{}");
  }
}

class RecordingSessionClient implements SessionReportClient {
  snapshot: SessionReportSnapshot = createSessionReportSnapshot();
  getState() {
    return Promise.resolve(this.snapshot);
  }
  getReportJson() {
    return Promise.resolve("{}");
  }
}

/** The shell's side of the mode and the clear, remembered as the shell remembers it. */
class RecordingServiceClient implements ServiceClient {
  on = false;
  clears: DtcClearRequest[] = [];
  constructor(
    private readonly session: RecordingSessionClient,
    private readonly answer: (request: DtcClearRequest) => Partial<DtcClearSnapshot> = () => ({}),
  ) {}
  setServiceMode(on: boolean) {
    this.on = on;
    this.session.snapshot = { ...this.session.snapshot, serviceMode: on };
    return Promise.resolve(this.session.snapshot);
  }
  getClearState() {
    return Promise.resolve(createDtcClearSnapshot());
  }
  clearDtcs(request: DtcClearRequest): Promise<DtcClearSnapshot> {
    this.clears.push(request);
    return Promise.resolve({
      ...createDtcClearSnapshot(),
      state: "CLEARED",
      ecuFamily: request.ecuFamily,
      routeId: "hs-can",
      routeValidation: "SYNTHETIC",
      protocol: "ISO14229",
      session: "0x03",
      requestHex: "14 FF FF FF",
      rawResponseHex: "54",
      codesBefore: [],
      codesAfter: [],
      reportAvailable: true,
      ...this.answer(request),
    });
  }
}

/** A code the self test logs, as the module's read after the run answers it. */
const loggedByTheTest: DtcSummary = {
  code: "B1D01",
  failureType: "11",
  status: "09",
  description: "Steering wheel switch circuit open",
  descriptionScope: "module",
  failureTypeText: null,
  failureTypeTexts: {},
  descriptionTexts: {},
  descriptionDataTexts: {},
  help: [],
  helpTexts: {},
  helpNote: null,
  helpPending: false,
};

/** The shell's side of a self test, remembered as the shell remembers it:
 *  the start, then a step or two, then the module's fixed status record. */
class RecordingRoutineClient implements RoutineRunClient {
  constructor(
    private readonly verdict: RoutineRunSnapshot["verdict"] = "PASSED",
    private readonly refusal: string | null = null,
    private readonly unanswered = 0,
    private readonly ending: Partial<RoutineRunSnapshot> = {},
  ) {}
  starts: RoutineRunRequest[] = [];
  steps = 0;
  stops = 0;
  private last: RoutineRunSnapshot = createRoutineRunSnapshot();
  getState() {
    return Promise.resolve(this.last);
  }
  start(request: RoutineRunRequest) {
    this.starts.push(request);
    const reset = request.routine ?? null;
    this.last = {
      ...createRoutineRunSnapshot(),
      state: "RUNNING",
      ecuFamily: request.ecuFamily,
      routine: reset ?? "0x0202",
      testId: request.testId,
      testName: reset === null ? "ODST_0202_PCM_HLP" : "Clear adaption values",
      // Read before the run: what it held is what its codes are set against.
      codesBefore: [],
      // As the core: a run that started has its time.
      startedUnixMs: 1_797_000_000_000 + this.starts.length,
      kind: reset === null ? "SELF_TEST" : "LEARNED_VALUES",
      screen: reset === null,
      routeId: "hs-can",
      routeValidation: "SYNTHETIC",
      session: "0x03",
      timeMs: reset === null ? 3000 : 5000,
      timeoutMs: 5000,
      resultHex: reset === null ? null : "00",
      exchanges: [
        ["10 03", "50 03 00 32 01 F4"],
        reset === null ? ["31 01 02 02", "71 01 02 02"] : ["31 01 04 06 00", "71 01 04 06 00"],
      ],
    };
    return Promise.resolve(this.last);
  }
  step() {
    this.steps += 1;
    if (this.last.state === "RUNNING" && !this.last.screen) {
      // A reset: asked for nothing, over once its time is.
      this.last = {
        ...this.last,
        state: "COMPLETED",
        elapsedMs: 5000,
        codesAfter: [],
        codesFound: [],
        exchanges: [...this.last.exchanges, ["3E 00", "7E 00"], ["10 01", "50 01 00 32 01 F4"]],
        reportAvailable: true,
      };
      return Promise.resolve(this.last);
    }
    if (this.last.state === "RUNNING" && this.steps >= 2) {
      this.last = {
        ...this.last,
        state: "COMPLETED",
        resultHex: "00 A5 5A",
        verdict: this.verdict,
        unanswered: this.unanswered,
        refusal: this.refusal,
        elapsedMs: 3100,
        // Read again once the run ended: one code that was not there before.
        codesAfter: [loggedByTheTest],
        codesFound: [loggedByTheTest],
        exchanges: [
          ...this.last.exchanges,
          ["3E 00", "7E 00"],
          ["31 03 02 02", "71 03 02 02 00 A5 5A"],
          ["10 01", "50 01 00 32 01 F4"],
        ],
        reportAvailable: true,
        ...this.ending,
      };
    }
    return Promise.resolve(this.last);
  }
  stop() {
    this.stops += 1;
    this.last = { ...this.last, state: "STOPPED", reportAvailable: true };
    return Promise.resolve(this.last);
  }
}

/** A battery that always answers the same reading, for the precondition. */
class FixedBatteryClient implements BatteryClient {
  constructor(private readonly fixed: BatteryReadSnapshot) {}
  getState() {
    return Promise.resolve(this.fixed);
  }
  start() {
    return Promise.resolve(this.fixed);
  }
  step() {
    return Promise.resolve(this.fixed);
  }
  finish() {
    return Promise.resolve(this.fixed);
  }
}

/** A last battery read in SDD's low band: 11.2 V under the 11.6 V edge. */
function lowBatteryRead(): BatteryReadSnapshot {
  return {
    ...createBatterySnapshot(),
    state: "FINISHED",
    planned: 1,
    asked: 1,
    answered: 1,
    modules: 1,
    routeValidation: "SYNTHETIC",
    readUnixMs: Date.now(),
    sddLowVoltageMaxMv: 11_600,
    readings: [
      {
        ecuFamily: "BCM",
        identifier: "0x402A",
        parameter: "Vehicle Battery Voltage",
        role: "VOLTAGE",
        headline: true,
        state: "SUCCEEDED",
        value: "11.2",
        unit: "V",
        routeId: "hs-can",
        routeValidation: "SYNTHETIC",
        rawResponseHex: "62 40 2A 68",
        negativeResponse: null,
        note: null,
        reason: null,
      },
    ],
  };
}

function renderApp(
  service: RecordingServiceClient,
  session: RecordingSessionClient,
  reads: TwoCodesClient,
  battery?: BatteryClient,
  modules: ModuleSurveyEntry[] = surveyed,
  routine: RoutineRunClient = new RecordingRoutineClient(),
) {
  return render(
    <App
      client={new BenchAdapterClient()}
      diagnosticClient={new IdleDiagnosticClient()}
      libraryClient={new SurveyingLibraryClient(modules)}
      routineRunClient={routine}
      routineStepMs={10}
      moduleReadClient={reads}
      serviceClient={service}
      sessionReportClient={session}
      batteryClient={battery}
      pollIntervalMs={60_000}
    />,
  );
}

describe("the service mode (ADR-0036)", () => {
  afterEach(() => {
    setCurrentLanguage("en");
    window.localStorage.removeItem(LANGUAGE_STORAGE_KEY);
  });

  it("is off until the person consents, then on for the session with a band saying so", async () => {
    const session = new RecordingSessionClient();
    const service = new RecordingServiceClient(session);
    renderApp(service, session, new TwoCodesClient());
    const toggle = await screen.findByRole("button", { name: "Service mode" });
    expect(toggle).toHaveAttribute("aria-pressed", "false");

    // The consent stands before the switch; declining leaves everything off.
    fireEvent.click(toggle);
    const consent = screen.getByRole("dialog", { name: "Service mode" });
    expect(within(consent).getByText(/undoes nothing by itself/)).toBeVisible();
    expect(within(consent).getByRole("button", { name: "Cancel" })).toHaveFocus();
    fireEvent.click(within(consent).getByRole("button", { name: "Cancel" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(service.on).toBe(false);

    // Accepting turns it on: the shell is told, the switch itself goes red
    // (pressed); no band anywhere (the owner, 2026-09-18).
    fireEvent.click(toggle);
    fireEvent.click(screen.getByRole("button", { name: "Turn the service mode on" }));
    await waitFor(() => expect(service.on).toBe(true));
    await waitFor(() =>
      expect(screen.getByRole("button", { name: "Service mode" })).toHaveAttribute(
        "aria-pressed",
        "true",
      ),
    );
    expect(screen.getByRole("button", { name: "Service mode" }).className).toContain("button--service");
    expect(screen.queryByText(/SERVICE MODE/)).toBeNull();

    // The same button turns it off again, without a question.
    fireEvent.click(screen.getByRole("button", { name: "Service mode" }));
    await waitFor(() => expect(service.on).toBe(false));
    await waitFor(() =>
      expect(screen.getByRole("button", { name: "Service mode" })).toHaveAttribute(
        "aria-pressed",
        "false",
      ),
    );
  });

  it("offers the clear only in the mode and only after the codes were read, asks once, and shows the answer", async () => {
    const session = new RecordingSessionClient();
    const service = new RecordingServiceClient(session);
    const reads = new TwoCodesClient();
    renderApp(service, session, reads);
    await screen.findByRole("button", { name: "Service mode" });

    // Survey, pick the PCM, read its codes: no clear is offered while the mode is off.
    fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "L405" } });
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
    fireEvent.click(await screen.findByRole("button", { name: "PCM: Reachable" }));
    await screen.findByRole("heading", { name: "PCM" });
    fireEvent.click(screen.getByRole("button", { name: "Read" }));
    // The code is on screen twice now, on purpose: in the list of what the
    // check found and in the module's own panel (2026-09-18).
    expect((await screen.findAllByText("P0300")).length).toBeGreaterThan(0);
    expect(screen.queryByRole("button", { name: "Clear the fault codes" })).toBeNull();

    // The mode goes on: the clear appears under the codes.
    fireEvent.click(screen.getByRole("button", { name: "Service mode" }));
    fireEvent.click(screen.getByRole("button", { name: "Turn the service mode on" }));
    const clearButton = await screen.findByRole("button", { name: "Clear the fault codes" });

    // One question, naming the module and what will be erased; the
    // confirming control names the operation.
    fireEvent.click(clearButton);
    const question = screen.getByRole("dialog", { name: "Clear the fault codes of PCM" });
    expect(within(question).getByText(/2 code\(s\) will be erased/)).toBeVisible();
    expect(within(question).getByText(/SERVICE_ROUTINE/)).toBeVisible();
    fireEvent.click(within(question).getByRole("button", { name: "Clear the codes of PCM" }));

    await waitFor(() => expect(service.clears).toHaveLength(1));
    expect(service.clears[0].ecuFamily).toBe("PCM");
    // Named by the read the person saw (2026-12-22).
    expect(service.clears[0].link).toBe(5);
    // The answer: accepted, in the extended session, on the bench, nothing left.
    expect(await screen.findByText("The module accepted the clear.")).toBeVisible();
    expect(screen.getByText(/in session 0x03/)).toBeVisible();
    expect(screen.getByText("Read again: no codes reported.")).toBeVisible();
  });

  /**
   * The one collective clear (ADR-0036, decision 3; built 2026-09-19): over
   * every module the check found codes in, after one question that lists
   * them, each module asked in turn and each answer recorded on its own;
   * the list of what the car answered follows the clears.
   */
  it("clears every module that answered with codes after one question, in turn", async () => {
    const session = new RecordingSessionClient();
    const service = new RecordingServiceClient(session);
    const reads = new TwoCodesClient();
    renderApp(service, session, reads, undefined, twoSurveyed);
    await screen.findByRole("button", { name: "Service mode" });

    // Survey both, check them all: four codes in two modules on the list.
    fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "L405" } });
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
    fireEvent.click(await screen.findByRole("button", { name: /^Check all modules/ }));
    await screen.findByRole("heading", { name: "4 fault code(s) in 2 module(s)" });
    // Nothing collective while the mode is off.
    expect(screen.queryByRole("button", { name: /^Clear the codes of all/ })).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "Service mode" }));
    fireEvent.click(screen.getByRole("button", { name: "Turn the service mode on" }));
    fireEvent.click(await screen.findByRole("button", { name: "Clear the codes of all 2 modules" }));

    // One question, listing the modules it will ask and what will be erased.
    const question = screen.getByRole("dialog", { name: "Clear the fault codes of 2 modules" });
    expect(within(question).getByText("PCM")).toBeVisible();
    expect(within(question).getByText("TCM")).toBeVisible();
    expect(
      within(question).getByText(/4 code\(s\) will be erased from 2 module\(s\), one module after another/),
    ).toBeVisible();
    fireEvent.click(within(question).getByRole("button", { name: "Clear the codes of 2 modules" }));

    // Each module in turn, each answer its own clear.
    await waitFor(() => expect(service.clears).toHaveLength(2));
    expect(service.clears.map((clear) => clear.ecuFamily)).toEqual(["PCM", "TCM"]);
    expect(
      await screen.findByText("Cleared in turn: 2 accepted, 0 refused, 0 unanswered, 0 not made."),
    ).toBeVisible();
    expect(service.clears.map((clear) => clear.link)).toEqual([5, 5]);
    // Read again, both empty: the list says so, and offers no second clear.
    expect(await screen.findByRole("heading", { name: "No fault codes" })).toBeVisible();
    expect(screen.queryByRole("button", { name: /^Clear the codes of all/ })).toBeNull();
  });

  /**
   * The on-demand self test (ADR-0036, step 2; built 2026-09-19): listed as
   * before while the mode is off; in the mode, one key under the test the
   * survey says how to run, one question with SDD's own instructions and the
   * time it takes, then the run stepped until the shell says it ended, and
   * what the module said of it in words, its bytes beside.
   */
  it("runs the self test after one question, steps it, and says what the module said of it", async () => {
    const session = new RecordingSessionClient();
    const service = new RecordingServiceClient(session);
    const routine = new RecordingRoutineClient();
    renderApp(service, session, new TwoCodesClient(), undefined, surveyed, routine);
    await screen.findByRole("button", { name: "Service mode" });
    fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "L405" } });
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
    fireEvent.click(await screen.findByRole("button", { name: "PCM: Reachable" }));
    await screen.findByRole("heading", { name: "PCM" });
    // A routine is confirmed on what was read of the car (2026-12-22).
    fireEvent.click(screen.getByRole("button", { name: "Read" }));
    expect((await screen.findAllByText("P0300")).length).toBeGreaterThan(0);
    // Listed, and not offered, while the mode is off.
    fireEvent.click(screen.getByText("Self tests this module declares"));
    expect(screen.getByText("ODST_0202_PCM_HLP")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Run the test" })).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "Service mode" }));
    fireEvent.click(screen.getByRole("button", { name: "Turn the service mode on" }));
    fireEvent.click(await screen.findByRole("button", { name: "Run the test" }));
    // One question: the module and the test, SDD's instructions, the times,
    // the class; the confirming control names the operation.
    const question = screen.getByRole("dialog", { name: "Run the self test on PCM" });
    expect(within(question).getByText("Make sure the ignition is switched on.")).toBeVisible();
    expect(within(question).getByText(/^It takes 3 s\./)).toBeVisible();
    expect(within(question).getByText(/SERVICE_ROUTINE/)).toBeVisible();
    fireEvent.click(within(question).getByRole("button", { name: "Run the test ODST_0202_PCM_HLP on PCM" }));

    await waitFor(() => expect(routine.starts).toHaveLength(1));
    expect(routine.starts[0]).toMatchObject({ ecuFamily: "PCM", testId: "202", link: 5 });
    // Stepped until the shell says it ended; the verdict, and its bytes.
    expect(await screen.findByText("The test passed.")).toBeVisible();
    expect(screen.getByText(/^The module answered: 00 A5 5A/)).toBeVisible();
    expect(routine.steps).toBeGreaterThanOrEqual(2);
    // And what it found: the code read after the run that was not there before.
    expect(screen.getByText("What the test found: 1 code(s)")).toBeVisible();
    // On the module's own list too, now that it was read before the test.
    expect(screen.getAllByText("Steering wheel switch circuit open").length).toBeGreaterThan(0);
    expect(screen.queryByText(/The module was silent/)).toBeNull();
  });

  /** The re-audit of 2026-12-22: a routine is confirmed on what was read of the car. */
  it("waits for a read of the module before it offers a routine (2026-12-22)", async () => {
    const session = new RecordingSessionClient();
    const service = new RecordingServiceClient(session);
    renderApp(service, session, new TwoCodesClient(), undefined, surveyed, new RecordingRoutineClient());
    await screen.findByRole("button", { name: "Service mode" });
    fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "L405" } });
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
    fireEvent.click(await screen.findByRole("button", { name: "PCM: Reachable" }));
    await screen.findByRole("heading", { name: "PCM" });
    fireEvent.click(screen.getByText("Self tests this module declares"));
    fireEvent.click(screen.getByRole("button", { name: "Service mode" }));
    fireEvent.click(screen.getByRole("button", { name: "Turn the service mode on" }));
    expect(await screen.findByRole("button", { name: "Run the test" })).toBeDisabled();
    expect(screen.getAllByText("Read the module first.").length).toBeGreaterThan(0);
    fireEvent.click(screen.getByRole("button", { name: "Read" }));
    await waitFor(() => expect(screen.getByRole("button", { name: "Run the test" })).toBeEnabled());
  });

  /** The re-audit of 2026-12-22, finding 01: a clear that may have reached the module is not called a failure. */
  it("says a clear the module did not answer is not known, and shows what it was read with again (2026-12-22)", async () => {
    const session = new RecordingSessionClient();
    const reads = new TwoCodesClient();
    const service = new RecordingServiceClient(session, () => ({
      state: "UNKNOWN",
      session: null,
      rawResponseHex: null,
      codesAfter: [loggedByTheTest],
    }));
    renderApp(service, session, reads);
    await screen.findByRole("button", { name: "Service mode" });
    fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "L405" } });
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
    fireEvent.click(await screen.findByRole("button", { name: "PCM: Reachable" }));
    await screen.findByRole("heading", { name: "PCM" });
    fireEvent.click(screen.getByRole("button", { name: "Read" }));
    expect((await screen.findAllByText("P0300")).length).toBeGreaterThan(0);
    fireEvent.click(screen.getByRole("button", { name: "Service mode" }));
    fireEvent.click(screen.getByRole("button", { name: "Turn the service mode on" }));
    fireEvent.click(await screen.findByRole("button", { name: "Clear the fault codes" }));
    fireEvent.click(
      within(screen.getByRole("dialog", { name: "Clear the fault codes of PCM" })).getByRole("button", {
        name: "Clear the codes of PCM",
      }),
    );
    expect(await screen.findByText("No answer came to the clear: whether the module cleared is not known.")).toBeVisible();
    expect(screen.queryByText("The clear was not made.")).toBeNull();
    expect(screen.getByText("Read again: 1 code(s) returned at once.")).toBeVisible();
  });

  /** The re-audit of 2026-12-22: a module that refused the clear holds what it held. */
  it("keeps a module's codes where the module refused the clear (2026-12-22)", async () => {
    const session = new RecordingSessionClient();
    const service = new RecordingServiceClient(session, () => ({
      state: "REFUSED",
      refusal: "ConditionsNotCorrect",
      codesAfter: null,
    }));
    renderApp(service, session, new TwoCodesClient());
    await screen.findByRole("button", { name: "Service mode" });
    fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "L405" } });
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
    fireEvent.click(await screen.findByRole("button", { name: "PCM: Reachable" }));
    await screen.findByRole("heading", { name: "PCM" });
    fireEvent.click(screen.getByRole("button", { name: "Read" }));
    expect(await screen.findByRole("heading", { name: "2 fault code(s) in 1 module(s)" })).toBeVisible();
    fireEvent.click(screen.getByRole("button", { name: "Service mode" }));
    fireEvent.click(screen.getByRole("button", { name: "Turn the service mode on" }));
    fireEvent.click(await screen.findByRole("button", { name: "Clear the fault codes" }));
    fireEvent.click(
      within(screen.getByRole("dialog", { name: "Clear the fault codes of PCM" })).getByRole("button", {
        name: "Clear the codes of PCM",
      }),
    );
    await waitFor(() => expect(service.clears).toHaveLength(1));
    expect(await screen.findByText(/The module refused the clear/)).toBeVisible();
    // Refused: what it held is what it holds, still on the list.
    expect(await screen.findByRole("heading", { name: "2 fault code(s) in 1 module(s)" })).toBeVisible();
  });

  /** The re-audit of 2026-12-22, finding 01: in turn, a module that did not answer is said apart. */
  it("says apart, in a collective clear, the module that did not answer (2026-12-22)", async () => {
    const session = new RecordingSessionClient();
    const service = new RecordingServiceClient(session, (request) =>
      request.ecuFamily === "TCM" ? { state: "UNKNOWN", codesAfter: null } : {},
    );
    renderApp(service, session, new TwoCodesClient(), undefined, twoSurveyed);
    await screen.findByRole("button", { name: "Service mode" });
    fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "L405" } });
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
    fireEvent.click(await screen.findByRole("button", { name: /^Check all modules/ }));
    await screen.findByRole("heading", { name: "4 fault code(s) in 2 module(s)" });
    fireEvent.click(screen.getByRole("button", { name: "Service mode" }));
    fireEvent.click(screen.getByRole("button", { name: "Turn the service mode on" }));
    fireEvent.click(await screen.findByRole("button", { name: "Clear the codes of all 2 modules" }));
    fireEvent.click(
      within(screen.getByRole("dialog", { name: "Clear the fault codes of 2 modules" })).getByRole("button", {
        name: "Clear the codes of 2 modules",
      }),
    );
    expect(await screen.findByText("Cleared in turn: 1 accepted, 0 refused, 1 unanswered, 0 not made.")).toBeVisible();
    expect(screen.getByText("TCM: no answer to the clear — whether it cleared is not known")).toBeVisible();
  });

  /** The re-audit of 2026-12-22: a test with nothing read before it calls no code new. */
  it("does not call a code new where the module was not read before the test (2026-12-22)", async () => {
    const session = new RecordingSessionClient();
    const service = new RecordingServiceClient(session);
    const routine = new RecordingRoutineClient("PASSED", null, 0, { codesBefore: null, codesFound: [] });
    renderApp(service, session, new TwoCodesClient(), undefined, surveyed, routine);
    await screen.findByRole("button", { name: "Service mode" });
    fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "L405" } });
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
    fireEvent.click(await screen.findByRole("button", { name: "PCM: Reachable" }));
    await screen.findByRole("heading", { name: "PCM" });
    fireEvent.click(screen.getByRole("button", { name: "Read" }));
    expect((await screen.findAllByText("P0300")).length).toBeGreaterThan(0);
    fireEvent.click(screen.getByText("Self tests this module declares"));
    fireEvent.click(screen.getByRole("button", { name: "Service mode" }));
    fireEvent.click(screen.getByRole("button", { name: "Turn the service mode on" }));
    fireEvent.click(await screen.findByRole("button", { name: "Run the test" }));
    fireEvent.click(
      within(screen.getByRole("dialog", { name: "Run the self test on PCM" })).getByRole("button", {
        name: "Run the test ODST_0202_PCM_HLP on PCM",
      }),
    );
    expect(
      await screen.findByText(
        "The module holds 1 code(s) now; which of them are new is not known: its codes were not read before the run.",
      ),
    ).toBeVisible();
    expect(screen.queryByText(/The test logged no new code/)).toBeNull();
    expect(screen.queryByText(/What the test found/)).toBeNull();
  });

  /** The re-audit of 2026-12-22, finding 01: a start that may have reached the module is not called unsent. */
  it("says it is not known whether the test ran where its start was not answered (2026-12-22)", async () => {
    const session = new RecordingSessionClient();
    const service = new RecordingServiceClient(session);
    const routine = new RecordingRoutineClient("PASSED", null, 0, {
      state: "UNKNOWN",
      verdict: null,
      resultHex: null,
      codesAfter: null,
      codesFound: [],
    });
    renderApp(service, session, new TwoCodesClient(), undefined, surveyed, routine);
    await screen.findByRole("button", { name: "Service mode" });
    fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "L405" } });
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
    fireEvent.click(await screen.findByRole("button", { name: "PCM: Reachable" }));
    await screen.findByRole("heading", { name: "PCM" });
    fireEvent.click(screen.getByRole("button", { name: "Read" }));
    expect((await screen.findAllByText("P0300")).length).toBeGreaterThan(0);
    fireEvent.click(screen.getByText("Self tests this module declares"));
    fireEvent.click(screen.getByRole("button", { name: "Service mode" }));
    fireEvent.click(screen.getByRole("button", { name: "Turn the service mode on" }));
    fireEvent.click(await screen.findByRole("button", { name: "Run the test" }));
    fireEvent.click(
      within(screen.getByRole("dialog", { name: "Run the self test on PCM" })).getByRole("button", {
        name: "Run the test ODST_0202_PCM_HLP on PCM",
      }),
    );
    expect(
      await screen.findByText(
        "Whether the test ran is not known: the module did not answer its start, or the cable was put to the car again under it.",
      ),
    ).toBeVisible();
    expect(screen.queryByText("The test was not run.")).toBeNull();
  });

  /** The re-audit of 2026-12-22, finding 07: the card and the summary keep one account of a module's codes. */
  const openPcm = async () => {
    await screen.findByRole("button", { name: "Service mode" });
    fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "L405" } });
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
    fireEvent.click(await screen.findByRole("button", { name: "PCM: Reachable" }));
    await screen.findByRole("heading", { name: "PCM" });
    fireEvent.click(screen.getByRole("button", { name: "Read" }));
    expect(await screen.findByRole("heading", { name: "2 fault code(s) in 1 module(s)" })).toBeVisible();
    fireEvent.click(screen.getByRole("button", { name: "Service mode" }));
    fireEvent.click(screen.getByRole("button", { name: "Turn the service mode on" }));
  };
  const runTheTest = async () => {
    fireEvent.click(screen.getByText("Self tests this module declares"));
    fireEvent.click(await screen.findByRole("button", { name: "Run the test" }));
    fireEvent.click(
      within(screen.getByRole("dialog", { name: "Run the self test on PCM" })).getByRole("button", {
        name: "Run the test ODST_0202_PCM_HLP on PCM",
      }),
    );
    expect(await screen.findByText("The test passed.")).toBeVisible();
  };
  const clearThem = async (service: RecordingServiceClient) => {
    fireEvent.click(await screen.findByRole("button", { name: "Clear the fault codes" }));
    fireEvent.click(
      within(screen.getByRole("dialog", { name: "Clear the fault codes of PCM" })).getByRole("button", {
        name: "Clear the codes of PCM",
      }),
    );
    await waitFor(() => expect(service.clears).toHaveLength(1));
  };

  it("lists the same codes on the card and in the summary after a self test (2026-12-22)", async () => {
    const session = new RecordingSessionClient();
    const service = new RecordingServiceClient(session);
    renderApp(service, session, new TwoCodesClient(), undefined, surveyed, new RecordingRoutineClient());
    await openPcm();
    await runTheTest();
    // The test logged B1D01 and the module holds it alone: the list says so, and the card does.
    expect(await screen.findByRole("heading", { name: "1 fault code(s) in 1 module(s)" })).toBeVisible();
    expect(screen.queryAllByText("P0300")).toEqual([]);
    expect(screen.getAllByText("B1D01").length).toBeGreaterThan(1);
  });

  it("says a module's codes are not known, and offers no clear of them, where it was not read again after a clear (2026-12-22)", async () => {
    const session = new RecordingSessionClient();
    const service = new RecordingServiceClient(session, () => ({ state: "CLEARED", codesAfter: null }));
    renderApp(service, session, new TwoCodesClient());
    await openPcm();
    await clearThem(service);
    expect(await screen.findByText("The module's codes are not known now: read them again.")).toBeVisible();
    expect(screen.queryAllByText("P0300")).toEqual([]);
    expect(screen.queryByRole("button", { name: "Clear the fault codes" })).toBeNull();
  });

  it("keeps one account of a module's codes through a value read, a self test and a clear not read again (2026-12-22)", async () => {
    const session = new RecordingSessionClient();
    const service = new RecordingServiceClient(session, () => ({ state: "CLEARED", codesAfter: null }));
    renderApp(service, session, new TwoCodesClient(), undefined, surveyed, new RecordingRoutineClient());
    await openPcm();
    // A value read: the card shows the value, and still the module's codes and the key that clears them.
    fireEvent.change(screen.getByLabelText("Operation"), { target: { value: "IDENTIFIER" } });
    fireEvent.change(screen.getByLabelText("Which value"), { target: { value: "0x1945" } });
    fireEvent.click(screen.getByRole("button", { name: "Read" }));
    expect(await screen.findByText("1726 rpm")).toBeVisible();
    expect(screen.getAllByText("P0300").length).toBeGreaterThan(1);
    expect(screen.getByRole("button", { name: "Clear the fault codes" })).toBeVisible();
    expect(screen.getByRole("button", { name: /^PCM: 2 fault code/ })).toBeVisible();
    expect(screen.getByRole("button", { name: /^Clear the codes of all/ })).toBeVisible();
    // The self test: the card, the list, the map and the collective clear say what it left.
    await runTheTest();
    expect(await screen.findByRole("heading", { name: "1 fault code(s) in 1 module(s)" })).toBeVisible();
    expect(screen.queryAllByText("P0300")).toEqual([]);
    expect(screen.getByRole("button", { name: /^PCM: 1 fault code/ })).toBeVisible();
    expect(screen.getByRole("button", { name: /^Clear the codes of all/ })).toBeVisible();
    expect(screen.getByRole("button", { name: "Clear the fault codes" })).toBeVisible();
    // The clear, not read again: none of them says what is there, and nothing offers to clear it.
    await clearThem(service);
    expect(await screen.findByText("The module's codes are not known now: read them again.")).toBeVisible();
    expect(screen.queryByRole("button", { name: "Clear the fault codes" })).toBeNull();
    expect(screen.queryByRole("button", { name: /^PCM: \d+ fault code/ })).toBeNull();
    expect(screen.queryByRole("button", { name: /^Clear the codes of all/ })).toBeNull();
    expect(screen.queryAllByText("B1D01").filter((node) => node.closest(".module-table") !== null)).toEqual([]);
  });

  /** ADR-0036, amended 2026-12-22: while a routine runs, no clear and no new session begin. */
  it("keeps the clear and the new session shut while a routine runs", async () => {
    const session = new RecordingSessionClient();
    const service = new RecordingServiceClient(session);
    const routine = new EndlessRoutineClient();
    renderApp(service, session, new TwoCodesClient(), undefined, surveyed, routine);
    await screen.findByRole("button", { name: "Service mode" });
    fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "L405" } });
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
    fireEvent.click(await screen.findByRole("button", { name: "PCM: Reachable" }));
    await screen.findByRole("heading", { name: "PCM" });
    fireEvent.click(screen.getByRole("button", { name: "Read" }));
    expect((await screen.findAllByText("P0300")).length).toBeGreaterThan(0);
    fireEvent.click(screen.getByRole("button", { name: "Service mode" }));
    fireEvent.click(screen.getByRole("button", { name: "Turn the service mode on" }));
    expect(await screen.findByRole("button", { name: "Clear the fault codes" })).toBeEnabled();
    expect(screen.getByRole("button", { name: "New session" })).toBeEnabled();

    fireEvent.click(screen.getByText("Self tests this module declares"));
    fireEvent.click(await screen.findByRole("button", { name: "Run the test" }));
    const question = screen.getByRole("dialog", { name: "Run the self test on PCM" });
    fireEvent.click(within(question).getByRole("button", { name: "Run the test ODST_0202_PCM_HLP on PCM" }));
    await waitFor(() => expect(routine.starts).toHaveLength(1));
    await waitFor(() => expect(screen.getByRole("button", { name: "New session" })).toBeDisabled());
    expect(screen.getByRole("button", { name: "Clear the fault codes" })).toBeDisabled();
  });

  /**
   * A test whose result SDD does not ask for, or the module does not give,
   * has still run: what it found is in the codes, and nothing on the screen
   * calls it refused (ADR-0036, amended 2026-12-19).
   */
  it("never calls a test that has run a refused one", async () => {
    for (const { client, said, gaveNone, silentTimes } of [
      { client: new RecordingRoutineClient(null), said: "The test has run.", gaveNone: false, silentTimes: 0 },
      {
        client: new RecordingRoutineClient(null, "SubFunctionNotSupported"),
        said: "The test has run.",
        gaveNone: true,
        silentTimes: 0,
      },
      {
        client: new RecordingRoutineClient("FAILED", null, 2),
        said: "The module says the test failed.",
        gaveNone: false,
        silentTimes: 2,
      },
    ]) {
      const session = new RecordingSessionClient();
      const service = new RecordingServiceClient(session);
      const view = renderApp(service, session, new TwoCodesClient(), undefined, surveyed, client);
      await screen.findByRole("button", { name: "Service mode" });
      fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "L405" } });
      fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
      fireEvent.click(await screen.findByRole("button", { name: "PCM: Reachable" }));
      await screen.findByRole("heading", { name: "PCM" });
      fireEvent.click(screen.getByRole("button", { name: "Read" }));
      expect((await screen.findAllByText("P0300")).length).toBeGreaterThan(0);
      fireEvent.click(screen.getByText("Self tests this module declares"));
      fireEvent.click(screen.getByRole("button", { name: "Service mode" }));
      fireEvent.click(screen.getByRole("button", { name: "Turn the service mode on" }));
      fireEvent.click(await screen.findByRole("button", { name: "Run the test" }));
      fireEvent.click(
        within(screen.getByRole("dialog", { name: "Run the self test on PCM" })).getByRole("button", {
          name: "Run the test ODST_0202_PCM_HLP on PCM",
        }),
      );
      expect(await screen.findByText(said)).toBeVisible();
      expect(screen.queryByText(/refused the test/)).toBeNull();
      expect(screen.queryAllByText(`The module was silent while it ran: ${silentTimes} time(s).`)).toHaveLength(
        silentTimes > 0 ? 1 : 0,
      );
      expect(screen.queryAllByText(/^Asked for its result, the module gave none/)).toHaveLength(gaveNone ? 1 : 0);
      view.unmount();
    }
  });

  /**
   * A test or a reset SDD runs only behind the module's security is listed
   * with that as the reason, and the service mode has no key for it.
   */
  it("says why a test and a reset are not run and offers no key for them", async () => {
    const closed: ModuleSurveyEntry[] = [
      {
        ...surveyed[0],
        selfTests: surveyed[0].selfTests.map((test) => ({ ...test, run: null, withheld: "PROTECTED_ACCESS" as const })),
        acceptedOperations: (surveyed[0].acceptedOperations ?? []).map((operation) =>
          operation.identifier === "0x0406"
            ? { ...operation, runnable: null, run: null, withheld: "NO_PROCEDURE" as const }
            : operation.identifier === "0x0404"
              ? { ...operation, withheld: "LIBRARY_OLDER" as const }
              : operation,
        ),
      },
    ];
    const session = new RecordingSessionClient();
    const service = new RecordingServiceClient(session);
    renderApp(service, session, new TwoCodesClient(), undefined, closed, new RecordingRoutineClient());
    await screen.findByRole("button", { name: "Service mode" });
    fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "L405" } });
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
    fireEvent.click(await screen.findByRole("button", { name: "PCM: Reachable" }));
    await screen.findByRole("heading", { name: "PCM" });
    fireEvent.click(screen.getByText("Self tests this module declares"));
    fireEvent.click(screen.getByText("What this module will accept"));
    fireEvent.click(screen.getByRole("button", { name: "Service mode" }));
    fireEvent.click(screen.getByRole("button", { name: "Turn the service mode on" }));
    expect(await screen.findByText(/^SDD opens the module's security before it runs this\./)).toBeVisible();
    expect(screen.getByText(/^SDD names this and does not say how to run it/)).toBeVisible();
    expect(screen.getByText(/^Your copy of the library is older/)).toBeVisible();
    expect(screen.queryByRole("button", { name: "Run the test" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Run the routine" })).toBeNull();
  });

  /**
   * A reset SDD runs only as one step of something larger (the third
   * amendment of that day): a seat reset and not calibrated after it is
   * left worse than it was found, so the row says why and has no key.
   */
  it("says that SDD resets this only inside a larger procedure", async () => {
    const part: ModuleSurveyEntry[] = [
      {
        ...surveyed[0],
        acceptedOperations: (surveyed[0].acceptedOperations ?? []).map((operation) =>
          operation.identifier === "0x0406"
            ? { ...operation, runnable: null, run: null, withheld: "PART_OF_PROCEDURE" as const }
            : operation,
        ),
      },
    ];
    const session = new RecordingSessionClient();
    const service = new RecordingServiceClient(session);
    renderApp(service, session, new TwoCodesClient(), undefined, part, new RecordingRoutineClient());
    await screen.findByRole("button", { name: "Service mode" });
    fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "L405" } });
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
    fireEvent.click(await screen.findByRole("button", { name: "PCM: Reachable" }));
    await screen.findByRole("heading", { name: "PCM" });
    fireEvent.click(screen.getByText("What this module will accept"));
    fireEvent.click(screen.getByRole("button", { name: "Service mode" }));
    fireEvent.click(screen.getByRole("button", { name: "Turn the service mode on" }));
    expect(await screen.findByText(/^SDD runs this only as one step of a larger procedure/)).toBeVisible();
    expect(screen.queryByRole("button", { name: "Run the routine" })).toBeNull();
  });

  /**
   * SDD offers a procedure by its own menu (ADR-0036, amendment of
   * 2026-12-19, the second): a reset no item of the car's menu runs, and
   * one whose offer the car's configuration decides, are listed with that
   * as the reason and have no key.
   */
  it("says that SDD does not offer a reset here, and that another waits for the configuration", async () => {
    const closed: ModuleSurveyEntry[] = [
      {
        ...surveyed[0],
        acceptedOperations: (surveyed[0].acceptedOperations ?? []).map((operation) =>
          operation.identifier === "0x0406"
            ? { ...operation, runnable: null, run: null, withheld: "NOT_OFFERED" as const }
            : operation.identifier === "0x0404"
              ? { ...operation, runnable: null, run: null, withheld: "CONFIGURATION_NOT_READ" as const }
              : operation,
        ),
      },
    ];
    const session = new RecordingSessionClient();
    const service = new RecordingServiceClient(session);
    renderApp(service, session, new TwoCodesClient(), undefined, closed, new RecordingRoutineClient());
    await screen.findByRole("button", { name: "Service mode" });
    fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "L405" } });
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
    fireEvent.click(await screen.findByRole("button", { name: "PCM: Reachable" }));
    await screen.findByRole("heading", { name: "PCM" });
    fireEvent.click(screen.getByText("What this module will accept"));
    fireEvent.click(screen.getByRole("button", { name: "Service mode" }));
    fireEvent.click(screen.getByRole("button", { name: "Turn the service mode on" }));
    expect(await screen.findByText(/^SDD's own menu does not offer this/)).toBeVisible();
    expect(screen.getByText(/^Whether SDD offers this depends on the car's configuration\. Read the configuration first\./)).toBeVisible();
    expect(screen.queryByRole("button", { name: "Run the routine" })).toBeNull();
  });

  /**
   * A reset of the reviewed table (ADR-0036, amendment of 2026-11-28):
   * listed under what the module will accept as before while the mode is
   * off; in the mode, one key under the entry the survey marked runnable
   * and none under the one it did not, one plain question saying what the
   * reset does, then the start, the time SDD gives it, and the module's own
   * answer to the start beside the word that it is done.
   */
  it("runs a reviewed reset after one plain question and says it is done", async () => {
    const session = new RecordingSessionClient();
    const service = new RecordingServiceClient(session);
    const routine = new RecordingRoutineClient();
    renderApp(service, session, new TwoCodesClient(), undefined, surveyed, routine);
    await screen.findByRole("button", { name: "Service mode" });
    fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "L405" } });
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
    fireEvent.click(await screen.findByRole("button", { name: "PCM: Reachable" }));
    await screen.findByRole("heading", { name: "PCM" });
    // A routine is confirmed on what was read of the car (2026-12-22).
    fireEvent.click(screen.getByRole("button", { name: "Read" }));
    expect((await screen.findAllByText("P0300")).length).toBeGreaterThan(0);
    fireEvent.click(screen.getByText("What this module will accept"));
    expect(screen.getByText("Clear adaption values")).toBeInTheDocument();
    expect(screen.getByText("VIN learn")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Run the routine" })).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "Service mode" }));
    fireEvent.click(screen.getByRole("button", { name: "Turn the service mode on" }));
    // One key: under the reset the table covers, none under the VIN learn.
    const keys = await screen.findAllByRole("button", { name: "Run the routine" });
    expect(keys).toHaveLength(1);
    fireEvent.click(keys[0]);
    const question = screen.getByRole("dialog", { name: "Run Clear adaption values on PCM" });
    expect(
      within(question).getByText(
        "The module forgets what it has learned and learns it again as the car is driven; until then it may behave differently.",
      ),
    ).toBeVisible();
    // When SDD says it is needed, and what its menu has done around it.
    expect(
      within(question).getByText("When the air mass meter or another part of the fuel injection has been replaced."),
    ).toBeVisible();
    expect(within(question).getAllByRole("listitem").map((item) => item.textContent)).toEqual([
      "Switch the ignition on, the engine not running.",
      "Switch the ignition off.",
      "Switch the ignition on again and clear the fault codes of this module.",
    ]);
    expect(within(question).getByText(/SERVICE_ROUTINE/)).toBeVisible();
    fireEvent.click(within(question).getByRole("button", { name: "Run Clear adaption values on PCM" }));

    await waitFor(() => expect(routine.starts).toHaveLength(1));
    expect(routine.starts[0]).toMatchObject({ ecuFamily: "PCM", testId: "", routine: "0x0406" });
    expect(await screen.findByText("Done: the module accepted it.")).toBeVisible();
    // What is left is the person's to do, and it is said once it is done.
    expect(screen.getByText("What to do now")).toBeVisible();
    expect(
      screen.getByText("Switch the ignition on again and clear the fault codes of this module."),
    ).toBeVisible();
    expect(screen.getByText(/^The module answered: 00/)).toBeVisible();
    expect(screen.getByText("No new code after the routine; the module holds 0 code(s).")).toBeVisible();

    // Another car is looked at: the same module of it says nothing of a reset
    // that was run on the one before.
    fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "L319" } });
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
    await waitFor(() => expect(screen.queryByText("Done: the module accepted it.")).toBeNull());
    expect(screen.queryByText("What to do now")).toBeNull();
  });

  /**
   * One number under two names in SDD's documents (ADR-0036, amended
   * 2026-12-15): the survey marks it not runnable and carries the other
   * name; the panel says both, and the service mode offers no key for it.
   */
  it("says a reset's second name and offers no key for it", async () => {
    const twoNames: ModuleSurveyEntry[] = [
      {
        ...surveyed[0],
        acceptedOperations: (surveyed[0].acceptedOperations ?? []).map((operation) =>
          operation.identifier === "0x0406"
            ? { ...operation, runnable: null, run: null, otherNames: ["Synthetic part replaced"] }
            : operation,
        ),
      },
    ];
    const session = new RecordingSessionClient();
    const service = new RecordingServiceClient(session);
    renderApp(service, session, new TwoCodesClient(), undefined, twoNames, new RecordingRoutineClient());
    await screen.findByRole("button", { name: "Service mode" });
    fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "L405" } });
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
    fireEvent.click(await screen.findByRole("button", { name: "PCM: Reachable" }));
    await screen.findByRole("heading", { name: "PCM" });
    fireEvent.click(screen.getByText("What this module will accept"));
    expect(screen.getByText("Clear adaption values")).toBeInTheDocument();
    expect(
      screen.getByText("SDD also calls this number “Synthetic part replaced”, so it cannot be run."),
    ).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Service mode" }));
    fireEvent.click(screen.getByRole("button", { name: "Turn the service mode on" }));
    // The mode is on - the self test has its key - and the reset has none.
    expect(await screen.findByRole("button", { name: "Run the test" })).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Run the routine" })).toBeNull();
  });

  it("repeats the low-battery line in the clear's confirmation (ADR-0030, 2026-09-19)", async () => {
    const session = new RecordingSessionClient();
    const service = new RecordingServiceClient(session);
    renderApp(service, session, new TwoCodesClient(), new FixedBatteryClient(lowBatteryRead()));
    await screen.findByRole("button", { name: "Service mode" });
    // The line stands under the header as soon as the reading is known.
    expect(await screen.findByText(/Connect an external power supply/)).toBeVisible();

    fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "L405" } });
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
    fireEvent.click(await screen.findByRole("button", { name: "PCM: Reachable" }));
    await screen.findByRole("heading", { name: "PCM" });
    fireEvent.click(screen.getByRole("button", { name: "Read" }));
    expect((await screen.findAllByText("P0300")).length).toBeGreaterThan(0);
    fireEvent.click(screen.getByRole("button", { name: "Service mode" }));
    fireEvent.click(screen.getByRole("button", { name: "Turn the service mode on" }));
    fireEvent.click(await screen.findByRole("button", { name: "Clear the fault codes" }));

    // And again inside the question, before anything is sent, beside the
    // other preconditions; the person still decides.
    const question = screen.getByRole("dialog", { name: "Clear the fault codes of PCM" });
    expect(within(question).getByText(/11\.2 V/)).toBeVisible();
    expect(within(question).getByText(/Connect an external power supply/)).toBeVisible();
    expect(within(question).getByRole("button", { name: "Clear the codes of PCM" })).toBeEnabled();
  });
});

/** A routine that runs on and on: what is shut while one runs stays shut. */
class EndlessRoutineClient extends RecordingRoutineClient {
  override step() {
    this.steps += 1;
    return this.getState();
  }
}
