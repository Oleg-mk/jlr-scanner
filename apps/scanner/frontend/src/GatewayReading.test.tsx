import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { App } from "./App";
import { createBenchSnapshot, type AdapterClient } from "./adapter";
import type { SubNetworkOutcome } from "./contracts.generated";
import { createDiagnosticSnapshot, type DiagnosticClient } from "./diagnostic";
import {
  createLibrarySnapshot,
  type LibraryClient,
  type ModuleSurveyEntry,
  type VehicleDescription,
} from "./library";
import { createModuleReadSnapshot, type DtcSummary } from "./moduleRead";
import { gatewayNote, lanes, moduleReasons, notListed, routeText, type ConfigurationWord } from "./networkMap";
import { buildReport, type SessionBundle } from "./printableReport";
import { createDtcClearSnapshot, type DtcClearRequest, type ServiceClient } from "./serviceMode";
import { createSessionReportSnapshot, type SessionReportClient } from "./sessionReport";
import {
  createSubNetworkSnapshot,
  readThroughGateway,
  type SubNetworkClient,
  type SubNetworkModuleRead,
  type SubNetworkReadSnapshot,
} from "./subNetworkRead";

/**
 * The modules behind a gateway (ADR-0036, amendment of 2026-12-17): offered
 * in the lane they stand in, only in the service mode and after a question
 * that names them; what they answer joins the car's other answers, and what
 * the gateway kept to itself is said as that.
 */

const connected = () => Promise.resolve(createBenchSnapshot(1));
const adapter: AdapterClient = {
  getState: connected,
  discover: connected,
  connect: connected,
  connectBench: connected,
  disconnect: connected,
};

const diagnostic: DiagnosticClient = {
  getState: () => Promise.resolve({ ...createDiagnosticSnapshot(), state: "READY" }),
  readCalibrationIdentification: () => Promise.resolve(createDiagnosticSnapshot()),
  getReportJson: () => Promise.resolve("{}"),
};

const gatewayModule: ModuleSurveyEntry = {
  ecuFamily: "FCDIM",
  name: "Front control/display interface module",
  names: {},
  applicability: "APPLICABLE",
  logicalNetwork: "CAN_MS",
  requestId: "0x7A5",
  responseId: "0x7AD",
  backendRoute: "ms-can",
  pins: "3/11",
  bitrateBps: 125_000,
  protocol: "ISO14229",
  routeValidation: "SOURCE_BACKED",
  identifierRead: { status: "REACHABLE", reasons: [] },
  dtcRead: { status: "REACHABLE", reasons: [] },
  readableIdentifiers: [],
  selfTests: [],
};

const behind = (ecuFamily: string, name: string, nodeAddress: string | null): ModuleSurveyEntry => ({
  ...gatewayModule,
  ecuFamily,
  name,
  logicalNetwork: "SUB_MOST",
  requestId: null,
  responseId: null,
  backendRoute: null,
  pins: null,
  bitrateBps: null,
  routeValidation: "",
  identifierRead: { status: "INDETERMINATE", reasons: ["behind a gateway"] },
  dtcRead: { status: "INDETERMINATE", reasons: ["behind a gateway"] },
  gateway: {
    mainNet: "CAN_MS",
    subNet: "SUB_MOST",
    module: "FCDIM_SYSTEM_A",
    accessMethod: "ROUTINE_CONTROL",
    layout: null,
    gatewayFamily: "FCDIM",
    nodeAddress,
  },
});

const surveyed = [
  gatewayModule,
  behind("AAM", "Audio amplifier module", "0x86"),
  behind("NCM", "Navigation control module", "0x68"),
  behind("TVM", "Television module", "0x87"),
  behind("CAV", "A module the data gives no address", null),
];

const library: LibraryClient = {
  getGenericIdentifiers: () => Promise.resolve([]),
  getLibrary: () => Promise.resolve({ ...createLibrarySnapshot(), state: "LOADED" }),
  loadDirectory: () => Promise.resolve(createLibrarySnapshot()),
  getCatalogue: () => Promise.resolve({ programmes: [] }),
  decodeVin: () => Promise.reject(new Error("not asked")),
  surveyVehicle: (vehicle: VehicleDescription) =>
    Promise.resolve({
      context: vehicle,
      modules: surveyed,
      reachable: 1,
      hypothesis: 0,
      unreachable: 4,
      message: "",
    }),
};

const fault: DtcSummary = {
  code: "B1D55",
  failureType: "13",
  status: "08",
  description: "Speaker circuit open",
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

function row(
  ecuFamily: string,
  nodeAddress: string,
  outcome: SubNetworkOutcome,
  dtcs: DtcSummary[] = [],
): SubNetworkModuleRead {
  const answered = outcome === "ANSWERED";
  return {
    ecuFamily,
    gateway: "FCDIM",
    nodeAddress,
    outcome,
    refusal: outcome === "NOT_PASSED_ON" ? "ConditionsNotCorrect" : null,
    partNumber: answered ? `SYNTH-${ecuFamily}` : null,
    gatewayPartNumber: "SYNTH-FCDIM",
    toldApart: answered,
    read: {
      ...createModuleReadSnapshot(),
      state: answered ? "SUCCEEDED" : "FAILED",
      ecuFamily,
      operation: "Read fault codes",
      routeId: "ms-can",
      routeValidation: "SYNTHETIC",
      requestHex: "19 02 AF",
      responder: answered ? nodeAddress : null,
      dtcs,
    },
  };
}

/** The core's side of the run: one module further at every look. */
class RunOfThree implements SubNetworkClient {
  starts: Array<{ subNetwork: string; context: VehicleDescription }> = [];
  finished = 0;
  private looks = 0;
  private readonly rows = [
    row("AAM", "0x86", "ANSWERED", [fault]),
    row("NCM", "0x68", "NOT_PASSED_ON"),
    row("TVM", "0x87", "GATEWAY_ANSWERED"),
  ];

  private at(asked: number): SubNetworkReadSnapshot {
    const over = asked >= this.rows.length;
    return {
      ...createSubNetworkSnapshot(),
      state: over ? "FINISHED" : "RUNNING",
      subNetwork: "SUB_MOST",
      routeValidation: "SYNTHETIC",
      planned: this.rows.length,
      asked,
      answered: Math.min(asked, 1),
      current: over ? null : this.rows[asked].ecuFamily,
      modules: this.rows.slice(0, asked),
      // The record joins the session one look after the last module.
      reportAvailable: over && this.looks === this.rows.length,
    };
  }

  getState() {
    this.looks += 1;
    return Promise.resolve(this.at(Math.min(this.looks, this.rows.length)));
  }
  start(subNetwork: string, context: VehicleDescription) {
    this.starts.push({ subNetwork, context });
    return Promise.resolve(this.at(0));
  }
  finish() {
    this.finished += 1;
    return Promise.resolve(this.at(this.looks));
  }
}

/** A run whose every look is the test's to give. */
class HeldRun implements SubNetworkClient {
  starts = 0;
  finished = 0;
  now: SubNetworkReadSnapshot = { ...createSubNetworkSnapshot(), state: "RUNNING", subNetwork: "SUB_MOST", planned: 3, current: "AAM" };
  refusal: SubNetworkReadSnapshot["error"] = null;
  getState() {
    return Promise.resolve(structuredClone(this.now));
  }
  start() {
    this.starts += 1;
    return Promise.resolve({ ...structuredClone(this.now), error: this.refusal });
  }
  finish() {
    this.finished += 1;
    return Promise.resolve(structuredClone(this.now));
  }
  with(rows: SubNetworkModuleRead[], over = false) {
    this.now = {
      ...this.now,
      state: over ? "FINISHED" : "RUNNING",
      asked: rows.length,
      answered: rows.filter((one) => one.outcome === "ANSWERED").length,
      current: null,
      modules: rows,
    };
  }
}

function open(run: SubNetworkClient) {
  let snapshot = { ...createSessionReportSnapshot() };
  let counted = 0;
  const session: SessionReportClient = {
    getState: () => {
      counted += 1;
      return Promise.resolve(snapshot);
    },
    getReportJson: () => Promise.resolve("{}"),
  };
  const clears: DtcClearRequest[] = [];
  const service: ServiceClient = {
    setServiceMode: (on) => {
      snapshot = { ...snapshot, serviceMode: on };
      return Promise.resolve(snapshot);
    },
    getClearState: () => Promise.resolve(createDtcClearSnapshot()),
    clearDtcs: (request) => {
      clears.push(request);
      return Promise.resolve(createDtcClearSnapshot());
    },
  };
  render(
    <App
      client={adapter}
      diagnosticClient={diagnostic}
      libraryClient={library}
      serviceClient={service}
      sessionReportClient={session}
      subNetworkClient={run}
      subNetworkLookMs={5}
      pollIntervalMs={60_000}
    />,
  );
  return { clears, sessionLooks: () => counted };
}

async function survey() {
  fireEvent.change(await screen.findByLabelText("Programme"), { target: { value: "SYNTHA" } });
  fireEvent.click(await screen.findByRole("button", { name: "Survey modules" }));
  await screen.findByRole("button", { name: /^FCDIM: / });
}

/** The service mode on, the question answered: the run begins. */
async function begin() {
  await survey();
  fireEvent.click(await screen.findByRole("button", { name: "Read these modules (3)" }));
  fireEvent.click(await screen.findByRole("button", { name: "Turn the service mode on" }));
  fireEvent.click(await screen.findByRole("button", { name: "Read 3 modules" }));
}

describe("the modules behind a gateway", () => {
  it("are read from their lane after the service mode's consent and a question that names them", async () => {
    const run = new RunOfThree();
    const { sessionLooks } = open(run);
    await survey();

    // The module with no address behind the gateway is not counted.
    expect(
      screen.getByText(/1 reachable over the adapter, 3 behind a gateway, 1 not reachable/),
    ).toBeInTheDocument();
    // The counts at the top say the same.
    const counts = within(screen.getByRole("list", { name: "Survey summary" }));
    expect(counts.getAllByRole("listitem").map((one) => one.textContent)).toEqual([
      "5 modules known",
      "1 reachable",
      "3 behind a gateway",
      "1 not reachable",
    ]);
    const key = await screen.findByRole("button", { name: "Read these modules (3)" });
    expect(screen.getByText(/The service mode is asked for first/)).toBeInTheDocument();
    fireEvent.click(key);

    // The mode's own consent first, then the operation's question.
    fireEvent.click(await screen.findByRole("button", { name: "Turn the service mode on" }));
    const question = await screen.findByRole("dialog", { name: "Read the modules behind FCDIM" });
    for (const named of ["AAM", "NCM", "TVM"]) {
      expect(within(question).getByText(named)).toBeInTheDocument();
    }
    expect(within(question).queryByText("CAV")).toBeNull();
    // On the page itself: the column of the panels would cut it.
    expect(question.closest(".flow-body")).toBeNull();
    expect(question.closest(".app-shell")).not.toBeNull();
    expect(within(question).getByText(/Nothing is written to any module/)).toBeInTheDocument();
    expect(run.starts).toHaveLength(0);
    const before = sessionLooks();
    fireEvent.click(within(question).getByRole("button", { name: "Read 3 modules" }));

    expect(await screen.findByText("1 of 3 modules behind FCDIM answered.")).toBeInTheDocument();
    expect(run.starts).toHaveLength(1);
    expect(run.starts[0].subNetwork).toBe("SUB_MOST");
    expect(run.starts[0].context.vehicleProgram).toBe("SYNTHA");
    // The session was counted again once its record had joined it.
    await waitFor(() => expect(sessionLooks()).toBeGreaterThan(before));

    // What answered is on the map and in the list; what did not is said so.
    expect(screen.getByRole("button", { name: "AAM: 1 fault code" })).toBeInTheDocument();
    expect(screen.getByText("Speaker circuit open")).toBeInTheDocument();
    expect(
      screen.getByText(/FCDIM did not pass the request on: not in the state the car is in now \(0x22\)\./),
    ).toBeInTheDocument();
    expect(
      screen.getByText(/FCDIM answered for itself, so nothing is known of this module\./),
    ).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "NCM: Behind FCDIM" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "CAV: Not reachable" })).toBeInTheDocument();
    // What it came to stands beside its key: no window says it once more.
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  /**
   * An F-Type's screen names the two modules on its ring and refuses the other
   * four (2026-12-20). Four lines of "did not pass the request on" told its
   * owner nothing; what he is told now is whether they should be there.
   */
  it("says of a module its gateway does not see what the configuration says of it", async () => {
    const run = new HeldRun();
    open(run);
    await begin();
    run.with([row("NCM", "0x68", "NOT_LISTED"), row("TVM", "0x87", "NOT_LISTED"), row("AAM", "0x86", "ANSWERED")], true);
    run.now = { ...run.now, planned: 1, asked: 1 };

    expect(await screen.findByText("1 of 1 modules behind FCDIM answered.")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "AAM: Answered" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "NCM: Not seen by FCDIM" })).toBeInTheDocument();
    expect(screen.getAllByText(/FCDIM does not see it on its network/).length).toBeGreaterThan(1);

    const amplifier = behind("AAM", "Audio amplifier module", "0x86");
    const optional: ModuleSurveyEntry = { ...amplifier, fitment: "optional" };
    const word = (verdict: "FITTED" | "NOT_FITTED"): ConfigurationWord => ({
      presence: { ecuFamily: "AAM", verdict, statement: null, causes: [] },
      because: "Amplifier: with",
    });
    expect(notListed(optional, "FCDIM", word("NOT_FITTED"))).toMatchObject({ state: "not_fitted", label: "Not fitted" });
    expect(notListed(optional, "FCDIM", word("FITTED")).detail).toContain("though the car's configuration says it is fitted");
    expect(notListed(optional, "FCDIM")).toMatchObject({ state: "optional_silent" });
    expect(notListed({ ...amplifier, fitment: "mandatory" }, "FCDIM").detail).toContain("though every such car has it");
  });

  it("offers no clear for a module that has no route of its own", async () => {
    open(new RunOfThree());
    await survey();
    fireEvent.click(await screen.findByRole("button", { name: "Read these modules (3)" }));
    fireEvent.click(await screen.findByRole("button", { name: "Turn the service mode on" }));
    fireEvent.click(await screen.findByRole("button", { name: "Read 3 modules" }));
    fireEvent.click(await screen.findByRole("button", { name: "AAM: 1 fault code" }));

    expect(await screen.findByText("Part number SYNTH-AAM, read through FCDIM.")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Clear the fault codes" })).toBeNull();
    expect(screen.queryByRole("button", { name: /^Clear the codes of all/ })).toBeNull();
  });

  it("sends nothing when the question is declined", async () => {
    const run = new RunOfThree();
    open(run);
    await survey();
    fireEvent.click(await screen.findByRole("button", { name: "Read these modules (3)" }));
    fireEvent.click(await screen.findByRole("button", { name: "Turn the service mode on" }));
    const question = await screen.findByRole("dialog", { name: "Read the modules behind FCDIM" });
    fireEvent.click(within(question).getByRole("button", { name: "Cancel" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(run.starts).toHaveLength(0);
  });

  it("does not ask again when the mode was declined for it and is switched on for something else", async () => {
    const run = new RunOfThree();
    open(run);
    await survey();
    fireEvent.click(await screen.findByRole("button", { name: "Read these modules (3)" }));
    const consent = await screen.findByRole("dialog", { name: "Service mode" });
    fireEvent.click(within(consent).getByRole("button", { name: "Cancel" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());

    fireEvent.click(screen.getByRole("button", { name: "Service mode" }));
    fireEvent.click(await screen.findByRole("button", { name: "Turn the service mode on" }));
    await waitFor(() =>
      expect(screen.getByRole("button", { name: "Service mode" })).toHaveAttribute("aria-pressed", "true"),
    );
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(run.starts).toHaveLength(0);
  });

  it("says beside the codes when the part number does not tell the module from its gateway", async () => {
    const run = new HeldRun();
    open(run);
    await begin();
    run.with([{ ...row("AAM", "0x86", "ANSWERED", [fault]), partNumber: null, toldApart: false }], true);
    const said = "Neither part number tells this module from FCDIM, so these codes may be FCDIM's.";
    expect(await screen.findByText(said)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "AAM: 1 fault code" })).toHaveAttribute(
      "title",
      expect.stringContaining(said),
    );
  });

  it("sends nothing else through the gateway while it is in use", async () => {
    const run = new HeldRun();
    open(run);
    await begin();
    expect(await screen.findByRole("button", { name: "Stop after this module (0/3)" })).toBeEnabled();
    expect(screen.getByRole("button", { name: /^Check all modules/ })).toBeDisabled();
    expect(screen.getByRole("button", { name: "Mileage" })).toBeDisabled();
    fireEvent.click(screen.getByRole("button", { name: /^FCDIM: / }));
    expect(await screen.findByRole("button", { name: "Read" })).toBeDisabled();
    run.with([], true);
    await waitFor(() => expect(screen.getByRole("button", { name: "Read" })).toBeEnabled());
  });

  it("shows nothing of a run begun for the car before, and begins no other until it is over", async () => {
    const run = new HeldRun();
    const { sessionLooks } = open(run);
    await begin();
    await screen.findByRole("button", { name: "Stop after this module (0/3)" });

    // Another survey: the run is told to end, and its answers are not this car's.
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
    await waitFor(() => expect(run.finished).toBe(1));
    run.with([row("AAM", "0x86", "ANSWERED", [fault])]);
    const key = await screen.findByRole("button", { name: "Read these modules (3)" });
    expect(key).toBeDisabled();
    const before = sessionLooks();
    run.with([row("AAM", "0x86", "ANSWERED", [fault])], true);
    await waitFor(() => expect(key).toBeEnabled());
    expect(sessionLooks()).toBeGreaterThan(before);
    expect(screen.getByRole("button", { name: "AAM: Behind FCDIM" })).toBeInTheDocument();
    expect(screen.queryByText("Speaker circuit open")).toBeNull();
  });

  it("does not take another run's progress for the one that was refused", async () => {
    const run = new HeldRun();
    run.refusal = {
      category: "UNSUPPORTED_VEHICLE_PROFILE",
      message: "The modules behind the gateway are not read",
      technicalDetails: "already being read",
      stage: "PREPARATION",
    };
    run.with([row("AAM", "0x86", "ANSWERED", [fault])]);
    open(run);
    await begin();
    expect(await screen.findByText("The modules behind the gateway are not read.")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "AAM: Behind FCDIM" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Read these modules (3)" })).toBeEnabled();
  });

  it("says what was read and why it stopped, when it ended before its time", async () => {
    const run = new HeldRun();
    open(run);
    await begin();
    run.with([row("AAM", "0x86", "ANSWERED"), row("NCM", "0x68", "GATEWAY_SILENT")], true);
    run.now.error = {
      category: "ADAPTER_COMMUNICATION_FAILED",
      message: "The link to the adapter was lost and the reading stopped",
      technicalDetails: null,
      stage: "RESPONSE_RECEPTION",
    };
    expect(
      await screen.findByText(
        "1 of 2 modules behind FCDIM answered. The link to the adapter was lost and the reading stopped.",
      ),
    ).toBeInTheDocument();
    expect(screen.getByText(/FCDIM did not answer\./)).toBeInTheDocument();
  });

  it("says by which way a module behind a gateway is read, and which is not", () => {
    const [, amplifier, , , lost] = surveyed;
    expect(readThroughGateway(amplifier)).toBe(true);
    expect(readThroughGateway(lost)).toBe(false);
    expect(readThroughGateway(gatewayModule)).toBe(false);
    // Read through its gateway, a module is not told what a route of its own lacks.
    expect(moduleReasons(amplifier)).toEqual([
      "Behind the gateway FCDIM_SYSTEM_A: it passes a request on only after a command. Read in the service mode, by the button of this lane.",
    ]);
    expect(routeText(amplifier)).toBe("through FCDIM, at 0x86");
    expect(lanes([amplifier])[0].route).toBe("behind FCDIM");
    expect(moduleReasons(lost).at(-1)).toContain("the loaded data gives this module no address there");
    expect(lanes([amplifier])[0].note).toContain("These modules sit behind FCDIM_SYSTEM_A");
    // A library issued before the gateway was recorded has only the bus's name.
    expect(gatewayNote(null, "SUB_MOST", false)).toContain("a library issued now names it");
    expect(gatewayNote(null, "CAN_HS", false)).toBeNull();
  });

  it("prints the run, with what the gateway kept to itself", () => {
    const bundle = {
      session_mode: "real",
      sub_network_reads: [
        {
          route_validation: "SOURCE_BACKED",
          modules: [
            {
              ecu_family: "AAM",
              gateway: "FCDIM",
              outcome: "ANSWERED",
              part_number: "SYNTH-AAM",
              told_apart: true,
              fault_codes: [{ code: "B1D55", failure_type: "13" }],
            },
            { ecu_family: "NCM", gateway: "FCDIM", outcome: "NOT_PASSED_ON", refusal: "ConditionsNotCorrect" },
            { ecu_family: "TVM", gateway: "FCDIM", outcome: "NOT_LISTED" },
          ],
        },
      ],
    } as SessionBundle;
    const said = (text: string, values?: Record<string, string | number>) =>
      text.replace(/\{(\w+)\}/g, (match, name: string) => String(values?.[name] ?? match));
    const section = buildReport(bundle, said, false).sections.find((entry) => entry.id === "sub-network-0");
    expect(section?.rows.map((cells) => cells.slice(1))).toEqual([
      ["AAM", "FCDIM", "SYNTH-AAM", "B1D55-13"],
      ["NCM", "FCDIM", "—", "FCDIM did not pass the request on: not in the state the car is in now (0x22)."],
      ["TVM", "FCDIM", "—", "FCDIM does not see it on its network: it is not fitted, or it is not working."],
    ]);
  });
});
