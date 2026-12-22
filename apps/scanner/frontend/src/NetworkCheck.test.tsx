import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { App } from "./App";
import { createEmptySnapshot, type AdapterClient, type AdapterSnapshot } from "./adapter";
import {
  createDiagnosticSnapshot,
  type DiagnosticClient,
  type DiagnosticSnapshot,
} from "./diagnostic";
import {
  createLibrarySnapshot,
  createVehicleDescription,
  type LibraryClient,
  type LibrarySnapshot,
  type ModuleSurveyEntry,
  type VehicleCatalogueSnapshot,
  type VinDecodeSnapshot,
  type VehicleDescription,
  type VehicleSurveySnapshot,
} from "./library";
import {
  createModuleReadSnapshot,
  type ModuleReadClient,
  type ModuleReadRequest,
  type ModuleReadSnapshot,
} from "./moduleRead";
import { missingDetail } from "./missingDetail";
import { FaultSummary } from "./components/FaultSummary";
import { checkableModules, configurationWord, lanes, moduleReasons, nodeStatus } from "./networkMap";
import { createCcfSnapshot, type CcfClient, type CcfReadSnapshot, type CcfReading } from "./ccf";
import type { ConfigurationPresence } from "./contracts.generated";
import { createCaptureSnapshot, type CaptureClient, type CaptureSnapshot } from "./capture";
import { silentBuses, silentBusText } from "./silentBus";

const connectedSnapshot = (): AdapterSnapshot => ({
  ...createEmptySnapshot(),
  state: "CONNECTED",
  adapters: [
    {
      name: "MongoosePro JLR",
      port: "COM7",
      usbVid: 0x18e1,
      usbPid: 0x0104,
      serialNumber: "SERIAL-COM7",
      driver: "usbser",
    },
  ],
  selectedAdapterPort: "COM7",
  adapter: {
    name: "MongoosePro JLR",
    port: "COM7",
    usbVid: 0x18e1,
    usbPid: 0x0104,
    serialNumber: "SERIAL-COM7",
    driver: "usbser",
    connectionStatus: "Connected",
    transport: "USB CDC / Serial",
    backend: "mongoose-jlr",
    boardInfo: { responseCommand: "0x8109", rawResponseHex: "AA BB CC" },
  },
  boardCommunication: "VERIFIED",
});

class FixedAdapterClient implements AdapterClient {
  constructor(private readonly fixed: AdapterSnapshot) {}
  getState() {
    return Promise.resolve(this.fixed);
  }
  discover() {
    return Promise.resolve(this.fixed);
  }
  connect() {
    return Promise.resolve(this.fixed);
  }
  connectBench() {
    return this.getState();
  }

  disconnect() {
    return Promise.resolve(this.fixed);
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

const documented = (ecuFamily: string, bus: string): ModuleSurveyEntry => ({
  ecuFamily,
  name: null,
  names: {},
  applicability: "APPLICABLE",
  logicalNetwork: bus,
  requestId: "0x7E0",
  responseId: "0x7E8",
  backendRoute: "hs-can",
  pins: "6/14",
  bitrateBps: 500_000,
  protocol: "ISO14229",
  routeValidation: "SOURCE_BACKED",
  identifierRead: { status: "REACHABLE", reasons: [] },
  dtcRead: { status: "REACHABLE", reasons: [] },
  readableIdentifiers: [],
  selfTests: [],
});

const surveyed: ModuleSurveyEntry[] = [
  {
    ...documented("BCM", "PT_HSCAN"),
    routeValidation: "UNVERIFIED",
    identifierRead: { status: "HYPOTHESIS", reasons: ["route is an unverified hypothesis"] },
    dtcRead: { status: "HYPOTHESIS", reasons: ["route is an unverified hypothesis"] },
  },
  documented("PCM", "CAN_HS"),
  documented("ABS", "CAN_HS"),
  {
    ...documented("TCM", "SUB_MOST"),
    backendRoute: null,
    pins: null,
    bitrateBps: null,
    identifierRead: { status: "INDETERMINATE", reasons: ["behind a gateway; no route"] },
    dtcRead: { status: "INDETERMINATE", reasons: ["behind a gateway; no route"] },
    gateway: { mainNet: "CAN_MS", subNet: "SUB_MOST", module: "ICM_SYSTEM_A", accessMethod: "ROUTINE_CONTROL", layout: null },
  },
];

class SurveyingLibraryClient implements LibraryClient {
  getGenericIdentifiers() {
    return Promise.resolve([]);
  }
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
      modules: surveyed,
      reachable: 2,
      hypothesis: 1,
      unreachable: 1,
      message: "4 modules known: 2 reachable, 1 on a hypothesised route, 1 not.",
    });
  }
}

class ScriptedModuleReadClient implements ModuleReadClient {
  requests: ModuleReadRequest[] = [];

  getState(): Promise<ModuleReadSnapshot> {
    return Promise.resolve(createModuleReadSnapshot());
  }

  read(request: ModuleReadRequest): Promise<ModuleReadSnapshot> {
    this.requests.push(request);
    const base = {
      ...createModuleReadSnapshot(),
      ecuFamily: request.ecuFamily,
      operation: "Read fault codes",
      routeId: "hs-can",
      requestHex: "19 02 AF",
    };
    if (request.ecuFamily === "BCM") {
      return Promise.resolve({
        ...base,
        state: "FAILED",
        error: {
          category: "NO_RESPONSE_FROM_ECU",
          message: "No answer from BCM",
          technicalDetails: null,
          stage: "RESPONSE_RECEPTION",
        },
      });
    }
    return Promise.resolve({
      ...base,
      state: "SUCCEEDED",
      responder: "0x7E8",
      rawResponseHex: "59 02 FF",
      reportAvailable: true,
    });
  }

  getReportJson() {
    return Promise.resolve("{}");
  }
}

/** A configuration row as the shell decodes it: SDD's title and option text. */
const tvReading: CcfReading = {
  ecuFamily: "BCM",
  role: "sync",
  block: "CCF",
  parameter: "PARAM_CCF_TV",
  group: "GROUP_CCF_TV",
  groupTitleEn: "TV screen",
  groupTitleRu: "Экран ТВ",
  titleEn: "",
  titleRu: "",
  kind: "ENUM",
  display: false,
  scope: "base",
  valueEn: "Without TV",
  valueRu: "Без ТВ",
  optionName: "TV_NO",
  optionCode: null,
  raw: 3,
  hex: null,
  note: null,
};

const tvNotFitted: ConfigurationPresence = {
  ecuFamily: "TVM",
  verdict: "NOT_FITTED",
  statement: "MODULE_DEFINITION",
  causes: [{ parameter: "PARAM_CCF_TV", option: "TV_NO", qualifier: "CM_QUAL_TV", value: "VAL_N_TV" }],
};

/** Reads the configuration in one step and says the TVM is not fitted. */
class ScriptedCcfClient implements CcfClient {
  private snapshot: CcfReadSnapshot = createCcfSnapshot();
  constructor(private readonly log: string[]) {}
  getState() {
    return Promise.resolve(this.snapshot);
  }
  start() {
    this.log.push("configuration");
    this.snapshot = { ...createCcfSnapshot(), state: "RUNNING", scheme: "did", masterModule: "BCM", planned: 1 };
    return Promise.resolve(this.snapshot);
  }
  step() {
    this.snapshot = {
      ...this.snapshot,
      state: "FINISHED",
      asked: 1,
      answered: 1,
      readings: [tvReading],
      presence: [tvNotFitted],
    };
    return Promise.resolve(this.snapshot);
  }
  finish() {
    return this.step();
  }
}

/** The optional TVM is silent, as is the BCM; everything else answers. */
class LoggingModuleReadClient extends ScriptedModuleReadClient {
  constructor(private readonly log: string[]) {
    super();
  }
  read(request: ModuleReadRequest): Promise<ModuleReadSnapshot> {
    this.log.push(request.ecuFamily);
    if (request.ecuFamily !== "TVM") return super.read(request);
    this.requests.push(request);
    return Promise.resolve({
      ...createModuleReadSnapshot(),
      ecuFamily: "TVM",
      state: "FAILED",
      error: {
        category: "NO_RESPONSE_FROM_ECU",
        message: "No answer from TVM",
        technicalDetails: null,
        stage: "RESPONSE_RECEPTION",
      },
    });
  }
}

class SurveyingWithTelevisionClient extends SurveyingLibraryClient {
  surveyVehicle(vehicle: VehicleDescription): Promise<VehicleSurveySnapshot> {
    return Promise.resolve({
      context: vehicle,
      modules: [...surveyed, { ...documented("TVM", "CAN_HS"), fitment: "optional" }],
      reachable: 3,
      hypothesis: 1,
      unreachable: 1,
      message: "",
    });
  }
}

/**
 * A programme whose engine module's data turns on the engine, as the first
 * tester's F-Type's does: surveyed without one, the PCM has no route.
 */
class EngineBoundLibraryClient extends SurveyingLibraryClient {
  surveys: VehicleDescription[] = [];
  getCatalogue(): Promise<VehicleCatalogueSnapshot> {
    return Promise.resolve({
      programmes: [
        {
          program: "PROGRAM-A",
          markers: [{ marker: "MY14", modelYearFrom: 2014, modelYearTo: null }],
          powertrains: ["V6SC", "V8SC"],
          variants: [],
        },
      ],
    });
  }
  surveyVehicle(vehicle: VehicleDescription): Promise<VehicleSurveySnapshot> {
    this.surveys.push(vehicle);
    const unresolved = {
      status: "NOT_APPLICABLE" as const,
      reasons: ["the vehicle description lacks a detail this module's data is qualified by"],
    };
    const modules = surveyed.map((module) =>
      module.ecuFamily === "PCM" && vehicle.powertrain === null
        ? {
            ...module,
            applicability: "INSUFFICIENT_CONTEXT" as const,
            backendRoute: null,
            identifierRead: unresolved,
            dtcRead: unresolved,
          }
        : module,
    );
    return Promise.resolve({ context: vehicle, modules, reachable: 0, hypothesis: 0, unreachable: 0, message: "" });
  }
}

/** The cable is gone from the second module on. */
class CableGoneClient extends ScriptedModuleReadClient {
  read(request: ModuleReadRequest): Promise<ModuleReadSnapshot> {
    if (this.requests.length === 0) return super.read(request);
    this.requests.push(request);
    return Promise.resolve({
      ...createModuleReadSnapshot(),
      ecuFamily: request.ecuFamily,
      state: "FAILED",
      error: {
        category: "ADAPTER_NOT_FOUND",
        message: "Adapter not found",
        technicalDetails: "The device does not recognize the command. (0x80070016)",
        stage: "ADAPTER_VALIDATION",
      },
    });
  }
}

function renderApp(client: ScriptedModuleReadClient) {
  return render(
    <App
      client={new FixedAdapterClient(connectedSnapshot())}
      diagnosticClient={new IdleDiagnosticClient()}
      libraryClient={new SurveyingLibraryClient()}
      moduleReadClient={client}
      pollIntervalMs={60_000}
    />,
  );
}

describe("network check", () => {
  it("reads every checkable module in lane order and marks what answered", async () => {
    const client = new ScriptedModuleReadClient();
    renderApp(client);
    await screen.findByRole("button", { name: "Read" });
    fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "L405" } });
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
    await screen.findByRole("button", { name: "TCM: Not reachable" });

    const checkAll = screen.getByRole("button", { name: "Check all modules (3)" });
    expect(checkAll).toBeEnabled();
    fireEvent.click(checkAll);

    expect(await screen.findByRole("button", { name: "BCM: No answer" })).toBeVisible();
    await waitFor(() => expect(client.requests).toHaveLength(3));
    // Documented lanes first, then the hypothesis; the unreachable module is never asked.
    expect(client.requests.map((request) => request.ecuFamily)).toEqual(["ABS", "PCM", "BCM"]);
    expect(client.requests.every((request) => request.kind === "FAULT_CODES")).toBe(true);
    expect(screen.getByRole("button", { name: "PCM: Answered" })).toBeVisible();
    expect(screen.getByRole("button", { name: "ABS: Answered" })).toBeVisible();
    expect(screen.getByRole("button", { name: "TCM: Not reachable" })).toBeVisible();

    // The map explains the silence, in words, when the node is chosen.
    fireEvent.click(screen.getByRole("button", { name: "BCM: No answer" }));
    expect(screen.getByText(/Silence does not confirm it/)).toBeVisible();

    fireEvent.click(screen.getByLabelText("Also try unverified routes"));
    expect(screen.getByRole("button", { name: "Check all modules (2)" })).toBeEnabled();
  });

  it("reads the car's configuration first and draws an optional module it rules out as not fitted (ADR-0046)", async () => {
    const log: string[] = [];
    const client = new LoggingModuleReadClient(log);
    render(
      <App
        client={new FixedAdapterClient(connectedSnapshot())}
        diagnosticClient={new IdleDiagnosticClient()}
        libraryClient={new SurveyingWithTelevisionClient()}
        moduleReadClient={client}
        ccfClient={new ScriptedCcfClient(log)}
        pollIntervalMs={60_000}
      />,
    );
    await screen.findByRole("button", { name: "Read" });
    fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "L319" } });
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
    await screen.findByRole("button", { name: "TVM: Reachable" });

    fireEvent.click(screen.getByRole("button", { name: "Check all modules (4)" }));
    expect(await screen.findByRole("button", { name: "TVM: Not fitted" })).toBeVisible();
    await waitFor(() => expect(client.requests).toHaveLength(4));
    // The configuration before any module; every module still asked.
    expect(log[0]).toBe("configuration");
    expect(log.slice(1).sort()).toEqual(["ABS", "BCM", "PCM", "TVM"]);
    // The BCM is not optional: its silence is still its own state.
    expect(screen.getByRole("button", { name: "BCM: No answer" })).toBeVisible();
    // The reason, in the configuration's own words.
    expect(screen.getByRole("button", { name: "TVM: Not fitted" })).toHaveAttribute(
      "title",
      "No answer, as the car's configuration says: TV screen: Without TV.",
    );
  });

  it("says before the check what a missing engine leaves out, and surveys again once it is chosen", async () => {
    const library = new EngineBoundLibraryClient();
    render(
      <App
        client={new FixedAdapterClient(connectedSnapshot())}
        diagnosticClient={new IdleDiagnosticClient()}
        libraryClient={library}
        moduleReadClient={new ScriptedModuleReadClient()}
        pollIntervalMs={60_000}
      />,
    );
    await screen.findByRole("option", { name: "PROGRAM-A" });
    fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "PROGRAM-A" } });
    fireEvent.change(screen.getByLabelText("Model years"), { target: { value: "MY14" } });
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));

    const said = await screen.findByText("The engine is not chosen. The check would leave out: PCM.");
    expect(screen.getByRole("button", { name: "Check all modules (2)" })).toBeEnabled();

    // Chosen where it is said: the car is surveyed again by itself, and the
    // module it turned on is in the check.
    const notice = said.parentElement!;
    fireEvent.change(within(notice).getByLabelText("Engine"), { target: { value: "V6SC" } });
    expect(await screen.findByRole("button", { name: "Check all modules (3)" })).toBeEnabled();
    expect(screen.queryByText(/The engine is not chosen/)).not.toBeInTheDocument();
    expect(library.surveys.map((vehicle) => vehicle.powertrain)).toEqual([null, "V6SC"]);
    // The car's card says the same.
    expect(screen.getByLabelText("Engine")).toHaveValue("V6SC");
  });

  it("names the detail to choose: the years, then the engine, then its variant, and never one the data has not", () => {
    const programme = {
      program: "PROGRAM-A",
      markers: [
        { marker: "MY05", modelYearFrom: 2005, modelYearTo: 2009 },
        { marker: "MY10", modelYearFrom: 2010, modelYearTo: null },
      ],
      powertrains: ["V6DIESEL", "V8NA"],
      variants: ["2.7L", "3L"],
      variantsByPowertrain: [
        { powertrain: "V6DIESEL", variants: ["2.7L", "3L"] },
        { powertrain: "V8NA", variants: [] },
      ],
    };
    const left = { ...documented("PCM", "CAN_HS"), applicability: "INSUFFICIENT_CONTEXT" as const };
    const asked = (car: Partial<VehicleDescription>, modules: ModuleSurveyEntry[] = [left]) =>
      missingDetail(
        {
          context: { ...createVehicleDescription(), vehicleProgram: "PROGRAM-A", ...car },
          modules,
          reachable: 0,
          hypothesis: 0,
          unreachable: 0,
          message: "",
        },
        { programmes: [programme] },
      );

    // On the map such a module is not another car's: the car is not yet
    // fully described (2026-12-19).
    const unresolved = { status: "NOT_APPLICABLE" as const, reasons: ["the vehicle description lacks a detail"] };
    expect(
      nodeStatus({ ...left, backendRoute: null, identifierRead: unresolved, dtcRead: unresolved }, undefined, false),
    ).toMatchObject({
      state: "not_applicable",
      label: "Car not fully described",
    });

    const years = asked({});
    expect(years?.detail).toBe("years");
    expect(years?.choose("MY10")).toMatchObject({ yearBreakpoint: "MY10", modelYear: 2010 });
    const engine = asked({ yearBreakpoint: "MY10" });
    expect(engine?.detail).toBe("engine");
    expect(engine?.options.map((option) => option.value)).toEqual(["V6DIESEL", "V8NA"]);
    const variant = asked({ yearBreakpoint: "MY10", powertrain: "V6DIESEL" });
    expect(variant?.detail).toBe("variant");
    expect(variant?.choose("3L")).toMatchObject({ powertrain: "V6DIESEL", variant: "3L" });
    // The V8 has no variants: what it lacks is not the person's to choose.
    expect(asked({ yearBreakpoint: "MY10", powertrain: "V8NA" })).toBeNull();
    expect(asked({ yearBreakpoint: "MY10", powertrain: "V6DIESEL", variant: "3L" })).toBeNull();
    // Nothing is left out, or the car is none the library names.
    expect(asked({}, [documented("PCM", "CAN_HS")])).toBeNull();
    expect(asked({ vehicleProgram: "PROGRAM-Z" })).toBeNull();
  });

  it("stops when the cable is gone, and blames no module for it", async () => {
    const client = new CableGoneClient();
    renderApp(client);
    await screen.findByRole("button", { name: "Read" });
    fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "L405" } });
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
    await screen.findByRole("button", { name: "TCM: Not reachable" });
    fireEvent.click(screen.getByRole("button", { name: "Check all modules (3)" }));

    expect(
      await screen.findByText(
        /^The cable was disconnected and the check stopped: 1 of 3 modules were asked\./,
      ),
    ).toHaveAttribute("role", "alert");
    // ABS answered, PCM met the missing cable, and BCM was never asked.
    expect(client.requests.map((request) => request.ecuFamily)).toEqual(["ABS", "PCM"]);
    expect(screen.getByRole("button", { name: "ABS: Answered" })).toBeVisible();
    expect(screen.getByRole("button", { name: "PCM: Reachable" })).toBeVisible();
    expect(screen.getByRole("button", { name: "Check all modules (3)" })).toBeEnabled();
  });

  it("names the gateway and the way through it from the data (ADR-0039)", () => {
    // A MOST module of an L319 of MY10: read on CAN_MS through the ACM by its
    // own address, with no command - a lane like any other.
    const byAddress: ModuleSurveyEntry = {
      ...documented("AAM", "SUB_MOST"),
      backendRoute: "ms-can",
      pins: "3/11",
      bitrateBps: 125_000,
      gateway: { mainNet: "CAN_MS", subNet: "SUB_MOST", module: "ACM_SYSTEM_A", accessMethod: "NETWORK_ADDRESSED", layout: null },
    };
    const [lane] = lanes([byAddress]);
    expect(lane.kind).toBe("documented");
    expect(lane.route).toBe("ms-can · pins 3/11 · 125 kbit/s");
    expect(lane.note).toBeNull();
    expect(checkableModules([byAddress], false).map((module) => module.ecuFamily)).toEqual(["AAM"]);

    // The same module on an L319 of MY05, whose data addresses the ring with
    // a 29-bit layout the data does not compose: not reached, and it says why.
    const enhanced: ModuleSurveyEntry = {
      ...surveyed[3],
      gateway: { mainNet: "CAN_MS", subNet: "SUB_MOST", module: "ACM_SYSTEM_A", accessMethod: "NETWORK_ADDRESSED", layout: "prefix=0x6F;main_net_mask=3" },
    };
    expect(moduleReasons(enhanced).at(-1)).toContain("29-bit layout whose composition is not in the data");
    expect(lanes([enhanced])[0].note).toContain("by network address on a 29-bit layout");
    // NGI of 2016 and later: read by the module's own address as well.
    const ngi: ModuleSurveyEntry = {
      ...documented("AAM", "NGI"),
      gateway: { mainNet: "CO_HSCAN", subNet: "NGI", module: "IMC_SYSTEM_A", accessMethod: "NGI_NETWORK_ADDRESSED", layout: null },
    };
    expect(lanes([ngi])[0].kind).toBe("documented");
    expect(lanes([ngi])[0].note).toBeNull();
    expect(checkableModules([ngi], false).map((module) => module.ecuFamily)).toEqual(["AAM"]);
    // Where no route is recorded for it, that is what is said.
    const unrouted: ModuleSurveyEntry = { ...surveyed[3], logicalNetwork: "NGI", gateway: ngi.gateway };
    expect(lanes([unrouted])[0].note).toContain("no adapter route is recorded for this car");
  });

  it("groups modules into lanes by bus, most useful first, and states each node", () => {
    const grouped = lanes(surveyed);
    expect(grouped.map((lane) => `${lane.name}:${lane.kind}`)).toEqual([
      "CAN_HS:documented",
      "PT_HSCAN:hypothesis",
      "SUB_MOST:unbound",
    ]);
    expect(grouped[0].route).toBe("hs-can · pins 6/14 · 500 kbit/s");
    expect(grouped[1].route).toBe("unverified: hs-can · pins 6/14 · 500 kbit/s");
    expect(grouped[2].route).toBe("not bound: behind a gateway; no route");
    // The lane names the gateway and the way through it from the data (ADR-0039).
    expect(grouped[2].note).toBe(
      "These modules sit behind ICM_SYSTEM_A, which passes a request on only after a command. They are read apart from the check, in the service mode.",
    );
    expect(checkableModules(surveyed, false).map((module) => module.ecuFamily)).toEqual([
      "PCM",
      "ABS",
    ]);

    expect(nodeStatus(surveyed[3], undefined, false)).toMatchObject({
      state: "unreachable",
      label: "Not reachable",
      detail: "behind a gateway; no route",
    });
    expect(
      nodeStatus(
        surveyed[1],
        {
          ...createModuleReadSnapshot(),
          state: "SUCCEEDED",
          ecuFamily: "PCM",
          negativeResponse: "serviceNotSupported (0x11)",
        },
        false,
      ),
    ).toMatchObject({ state: "declined", label: "Declined" });
    // An answer to another request than the codes says nothing of them (2026-12-22).
    expect(
      nodeStatus(
        surveyed[1],
        {
          ...createModuleReadSnapshot(),
          state: "SUCCEEDED",
          ecuFamily: "PCM",
          operation: "Read identifier 0x1945",
          dataHex: "1A F8",
        },
        false,
      ),
    ).toMatchObject({ state: "answered", label: "Answered", detail: "Answered from the module." });
  });

  it("draws a silent optional module as not fitted, and only a silent mandatory one as a fault", () => {
    const silent = (ecuFamily: string): ModuleReadSnapshot => ({
      ...createModuleReadSnapshot(),
      state: "FAILED",
      ecuFamily,
      error: {
        category: "NO_RESPONSE_FROM_ECU",
        message: `No answer from ${ecuFamily}`,
        technicalDetails: null,
        stage: "RESPONSE_RECEPTION",
      },
    });
    // The CCM of an L319 of MY10: optional in its platform document.
    const ccm: ModuleSurveyEntry = { ...documented("CCM", "CAN_HS"), fitment: "optional" };
    expect(nodeStatus(ccm, silent("CCM"), false)).toMatchObject({
      state: "optional_silent",
      label: "Optional, not fitted?",
    });
    // The BCM of the same car: mandatory, so its silence stays a fault.
    const bcm: ModuleSurveyEntry = { ...documented("BCM", "CAN_HS"), fitment: "mandatory" };
    expect(nodeStatus(bcm, silent("BCM"), false)).toMatchObject({ state: "silent", label: "No answer" });
    // A library issued before the fitment was exported, or a `dealer`
    // module: what SDD draws is not known, so the silence stays a fault.
    expect(nodeStatus(documented("RBM", "CAN_HS"), silent("RBM"), false).state).toBe("silent");
    const dealer: ModuleSurveyEntry = { ...documented("RBM", "CAN_HS"), fitment: "dealer" };
    expect(nodeStatus(dealer, silent("RBM"), false).state).toBe("silent");
    // The VIM of the same car: optional too, but SDD wakes it through the
    // BCM, whose security it opens first, and this product opens none - so
    // its silence is expected, not "not fitted" and not a fault.
    const vim: ModuleSurveyEntry = {
      ...documented("VIM", "CAN_HS"),
      fitment: "optional",
      wake: { module: "BCM_SYSTEM_A", method: "VIM_CONNECT_01" },
    };
    const status = nodeStatus(vim, silent("VIM"), false);
    expect(status.state).toBe("needs_wakeup");
    expect(status.detail).toContain("BCM_SYSTEM_A");
    expect(status.detail).toContain("opens no module's security");
  });

  it("reads an optional module's silence against the car's configuration (ADR-0046)", () => {
    const silent: ModuleReadSnapshot = {
      ...createModuleReadSnapshot(),
      state: "FAILED",
      ecuFamily: "TVM",
      error: {
        category: "NO_RESPONSE_FROM_ECU",
        message: "No answer from TVM",
        technicalDetails: null,
        stage: "RESPONSE_RECEPTION",
      },
    };
    const tvm: ModuleSurveyEntry = { ...documented("TVM", "SUB_MOST"), fitment: "optional" };
    const notFitted = configurationWord("TVM", [tvNotFitted], [tvReading]);
    expect(notFitted?.because).toBe("TV screen: Without TV");
    expect(nodeStatus(tvm, silent, false, notFitted)).toMatchObject({ state: "not_fitted", label: "Not fitted" });

    // Fitted by the module's own definition, and silent: amber, not red.
    const fitted = configurationWord(
      "TVM",
      [{ ...tvNotFitted, verdict: "FITTED", causes: [{ ...tvNotFitted.causes[0], option: "DIGITAL", value: "VAL_TV" }] }],
      [{ ...tvReading, valueEn: "Digital", optionName: "DIGITAL" }],
    );
    expect(nodeStatus(tvm, silent, false, fitted)).toMatchObject({
      state: "fitted_silent",
      label: "Fitted, no answer",
    });

    // Nothing decided, or no configuration read: SDD's own square, as before.
    expect(configurationWord("TVM", [{ ...tvNotFitted, verdict: "UNDETERMINED", causes: [] }], [])).toBeUndefined();
    expect(configurationWord("TVM", undefined, [])).toBeUndefined();
    expect(nodeStatus(tvm, silent, false, undefined).state).toBe("optional_silent");

    // A row the readings do not carry still names itself.
    expect(configurationWord("TVM", [tvNotFitted], [])?.because).toBe("PARAM_CCF_TV: TV_NO");

    // Answering where the configuration rules the module out is a finding.
    const answered: ModuleReadSnapshot = {
      ...createModuleReadSnapshot(),
      state: "SUCCEEDED",
      ecuFamily: "TVM",
      responder: "0x70F",
      rawResponseHex: "59 02 FF",
    };
    const status = nodeStatus(tvm, answered, false, notFitted);
    expect(status.state).toBe("answered");
    expect(status.detail).toContain("the configuration may not match the car");

    // A mandatory module keeps its fault whatever the word.
    const bcm: ModuleSurveyEntry = { ...documented("BCM", "CAN_HS"), fitment: "mandatory" };
    expect(nodeStatus(bcm, { ...silent, ecuFamily: "BCM" }, false, notFitted).state).toBe("silent");
  });
});

/** Three medium-speed modules beside the surveyed ones, all of them silent. */
const bodyModule = (ecuFamily: string): ModuleSurveyEntry => ({
  ...documented(ecuFamily, "CAN_MS"),
  backendRoute: "ms-can",
  pins: "3/11",
  bitrateBps: 125_000,
});
const bodyModules = ["HVAC", "DDM", "PDM"].map(bodyModule);

const unanswered = (ecuFamily: string, requestReachedBus: boolean | null): ModuleReadSnapshot => ({
  ...createModuleReadSnapshot(),
  ecuFamily,
  state: "FAILED",
  requestReachedBus,
  error: {
    category: "NO_RESPONSE_FROM_ECU",
    message: "No response from ECU",
    technicalDetails: null,
    stage: "RESPONSE_RECEPTION",
  },
});
const answeredRead = (ecuFamily: string, requestReachedBus: boolean | null): ModuleReadSnapshot => ({
  ...createModuleReadSnapshot(),
  ecuFamily,
  state: "SUCCEEDED",
  requestReachedBus,
});

describe("a bus on which nothing answered", () => {
  const pcm = documented("PCM", "CAN_HS");

  it("is one only when every one of several modules on it was silent", () => {
    const silent = bodyModules.map((module) => ({
      module,
      snapshot: unanswered(module.ecuFamily, false),
    }));
    const heardFrom = { module: pcm, snapshot: answeredRead("PCM", true) };
    expect(silentBuses([heardFrom, ...silent])).toEqual([
      { routeId: "ms-can", pins: "3/11", asked: 3, reached: "none" },
    ]);
    // One answer on the pair, or too few modules to speak of a bus.
    const [first, ...rest] = silent;
    if (first === undefined) throw new Error("three modules");
    expect(
      silentBuses([...rest, { module: first.module, snapshot: answeredRead("HVAC", true) }]),
    ).toEqual([]);
    expect(silentBuses([heardFrom, ...rest])).toEqual([]);
    // A module the adapter could not ask was not silent.
    const refused = unanswered("HVAC", null);
    refused.error = { ...refused.error!, category: "CAN_CONNECTION_FAILED" };
    expect(silentBuses([{ module: first.module, snapshot: refused }, ...rest])).toEqual([]);
  });

  it("says the requests never got onto it only where the adapter says so of others", () => {
    const silent = bodyModules.map((module) => ({
      module,
      snapshot: unanswered(module.ecuFamily, false),
    }));
    // An adapter that never says a transmit completed says nothing by it.
    expect(
      silentBuses([{ module: pcm, snapshot: answeredRead("PCM", false) }, ...silent])[0]?.reached,
    ).toBeNull();
    const reached = bodyModules.map((module) => ({
      module,
      snapshot: unanswered(module.ecuFamily, true),
    }));
    expect(silentBuses(reached)[0]?.reached).toBe("some");
  });

  it("says what is known and names no cause", () => {
    const bus = { routeId: "ms-can", pins: "3/11", asked: 28, reached: "none" as const };
    const quiet = { ...createCaptureSnapshot(), state: "COMPLETED" as const };
    expect(silentBusText({ ...bus, heard: quiet })).toBe(
      "MS-CAN (pins 3/11): none of the 28 modules answered. No request got onto this bus. Listened to for 3 s: nothing was heard.",
    );
    expect(
      silentBusText({ ...bus, reached: "some", heard: { ...quiet, frames: 900, framesPerSecond: 300 } }),
    ).toBe(
      "MS-CAN (pins 3/11): none of the 28 modules answered. The requests got onto this bus. Listened to for 3 s: there is traffic on it, about 300 frames a second.",
    );
    expect(
      silentBusText({ ...bus, reached: null, heard: { ...createCaptureSnapshot(), state: "FAILED" } }),
    ).toBe("MS-CAN (pins 3/11): none of the 28 modules answered. It could not be listened to.");
  });

  it("is listened to once at the end of the check and said above the map", async () => {
    const listened: [string, number][] = [];
    const captureClient: CaptureClient = {
      getState: () => Promise.resolve(createCaptureSnapshot()),
      listen: (routeId, seconds): Promise<CaptureSnapshot> => {
        listened.push([routeId, seconds]);
        return Promise.resolve({ ...createCaptureSnapshot(), state: "COMPLETED", routeId });
      },
      getCaptureJson: () => Promise.resolve("{}"),
    };
    class SilentBodyClient extends ScriptedModuleReadClient {
      read(request: ModuleReadRequest): Promise<ModuleReadSnapshot> {
        this.requests.push(request);
        const body = bodyModules.some((module) => module.ecuFamily === request.ecuFamily);
        return Promise.resolve(
          body ? unanswered(request.ecuFamily, false) : answeredRead(request.ecuFamily, true),
        );
      }
    }
    class SurveyingWithBodyClient extends SurveyingLibraryClient {
      surveyVehicle(vehicle: VehicleDescription): Promise<VehicleSurveySnapshot> {
        return Promise.resolve({
          context: vehicle,
          modules: [pcm, ...bodyModules],
          reachable: 4,
          hypothesis: 0,
          unreachable: 0,
          message: "",
        });
      }
    }
    render(
      <App
        client={new FixedAdapterClient(connectedSnapshot())}
        diagnosticClient={new IdleDiagnosticClient()}
        libraryClient={new SurveyingWithBodyClient()}
        moduleReadClient={new SilentBodyClient()}
        captureClient={captureClient}
        pollIntervalMs={60_000}
      />,
    );
    await screen.findByRole("button", { name: "Read" });
    fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "L322" } });
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
    fireEvent.click(await screen.findByRole("button", { name: "Check all modules (4)" }));

    expect(
      await screen.findByText(
        "MS-CAN (pins 3/11): none of the 3 modules answered. No request got onto this bus. Listened to for 3 s: nothing was heard.",
      ),
    ).toBeVisible();
    expect(listened).toEqual([["ms-can", 3]]);
  });
});

describe("the list of what the car answered", () => {
  it("counts a refusal apart, and says there are no codes only where the modules gave them (2026-12-22)", () => {
    const read = (ecuFamily: string, more: Partial<ModuleReadSnapshot> = {}): ModuleReadSnapshot => ({
      ...createModuleReadSnapshot(),
      state: "SUCCEEDED",
      ecuFamily,
      operation: "Read fault codes",
      ...more,
    });
    const refused = read("PCM", { negativeResponse: "ConditionsNotCorrect" });
    const { rerender } = render(<FaultSummary results={{ PCM: refused }} modules={surveyed} onSelect={() => {}} />);
    expect(screen.getByRole("heading", { name: "No module gave its fault codes" })).toBeVisible();
    expect(screen.getByText("1 module(s) asked, 0 answered with nothing, 1 refused, 0 did not answer.")).toBeVisible();

    rerender(<FaultSummary results={{ PCM: refused, ABS: read("ABS") }} modules={surveyed} onSelect={() => {}} />);
    expect(screen.getByRole("heading", { name: "No fault codes among the modules that gave them" })).toBeVisible();

    rerender(<FaultSummary results={{ ABS: read("ABS") }} modules={surveyed} onSelect={() => {}} />);
    expect(screen.getByRole("heading", { name: "No fault codes" })).toBeVisible();
  });
});
