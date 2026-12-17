import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { useState } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { App } from "./App";
import { createEmptySnapshot, type AdapterClient, type AdapterSnapshot } from "./adapter";
import { createCaptureSnapshot } from "./capture";
import { createDiagnosticSnapshot } from "./diagnostic";
import { LANGUAGE_STORAGE_KEY, setCurrentLanguage } from "./i18n";
import {
  createLibrarySnapshot,
  type LibraryClient,
  type ModuleSurveyEntry,
  type VehicleDescription,
} from "./library";
import {
  createModuleReadSnapshot,
  type ModuleReadRequest,
  type ModuleReadSnapshot,
} from "./moduleRead";
import { resetParameterNames } from "./parameterNames";
import { createSessionReportSnapshot, type SessionReportSnapshot } from "./sessionReport";
import { steady } from "./steady";

/** How many times each panel of the page has been drawn, by the panel's own name. */
const drawn = vi.hoisted(() => new Map<string, number>());

vi.mock("./steady", async (importOriginal) => {
  const actual = await importOriginal<typeof import("./steady")>();
  const counted: typeof actual.steady = (Panel) =>
    actual.steady((props) => {
      drawn.set(Panel.name, (drawn.get(Panel.name) ?? 0) + 1);
      return Panel(props);
    });
  return { ...actual, steady: counted };
});

const times = (panel: string) => drawn.get(panel) ?? 0;

/**
 * A step of a check, until 2026-12-17, drew the whole page anew, twice for
 * every module. Slowed to the pace of an old laptop that took longer than the
 * modules took to answer, and most of it was the list of the live reading,
 * which a check does not touch.
 */

const connected: AdapterSnapshot = {
  ...createEmptySnapshot(),
  state: "CONNECTED",
  selectedAdapterPort: "COM7",
  boardCommunication: "VERIFIED",
};

/** Answers with a new object every time, as the shell does. */
const adapter: AdapterClient = {
  getState: () => Promise.resolve(structuredClone(connected)),
  discover: () => Promise.resolve(structuredClone(connected)),
  connect: () => Promise.resolve(structuredClone(connected)),
  connectBench: () => Promise.resolve(structuredClone(connected)),
  disconnect: () => Promise.resolve(structuredClone(connected)),
};

const module = (ecuFamily: string): ModuleSurveyEntry => ({
  ecuFamily,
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
  readableIdentifiers: [
    { identifier: "0xDD01", parameters: ["Total distance"], parameterTexts: {}, quantity: true, qualification: "module" },
  ],
  selfTests: [],
});

const library: LibraryClient = {
  getGenericIdentifiers: () => Promise.resolve([]),
  getLibrary: () => Promise.resolve({ ...createLibrarySnapshot(), state: "LOADED" }),
  loadDirectory: () => Promise.resolve(createLibrarySnapshot()),
  getCatalogue: () => Promise.resolve({ programmes: [] }),
  decodeVin: () => Promise.reject(new Error("not asked")),
  surveyVehicle: (vehicle: VehicleDescription) =>
    Promise.resolve({
      context: vehicle,
      modules: ["ABS", "BCM", "IPC", "PCM"].map(module),
      reachable: 4,
      hypothesis: 0,
      unreachable: 0,
      message: "",
    }),
};

const diagnostic = {
  getState: () => Promise.resolve(createDiagnosticSnapshot()),
  readCalibrationIdentification: () => Promise.resolve(createDiagnosticSnapshot()),
  getReportJson: () => Promise.resolve("{}"),
};

const capture = {
  getState: () => Promise.resolve(createCaptureSnapshot()),
  listen: () => Promise.resolve(createCaptureSnapshot()),
  getCaptureJson: () => Promise.resolve("{}"),
};

/** Modules that answer when the test says so, and the session that counts them. */
function car() {
  const waiting: Array<() => void> = [];
  let moduleReads = 0;
  return {
    reads: {
      getState: () => Promise.resolve(createModuleReadSnapshot()),
      getReportJson: () => Promise.resolve("{}"),
      read: (request: ModuleReadRequest) =>
        new Promise<ModuleReadSnapshot>((resolve) => {
          waiting.push(() => {
            moduleReads += 1;
            resolve({
              ...createModuleReadSnapshot(),
              state: "SUCCEEDED",
              ecuFamily: request.ecuFamily,
              operation: "Read fault codes",
              responder: "0x7E8",
              reportAvailable: true,
            });
          });
        }),
    },
    session: {
      getState: (): Promise<SessionReportSnapshot> =>
        Promise.resolve({ ...createSessionReportSnapshot(), moduleReads, reportAvailable: moduleReads > 0 }),
      getReportJson: () => Promise.resolve("{}"),
    },
    /** The module asked answers, and what follows on the screen settles. */
    answer: async (family: string) => {
      await waitFor(() => expect(waiting).toHaveLength(1));
      await act(async () => {
        waiting.shift()?.();
        await new Promise((resolve) => setTimeout(resolve, 20));
      });
      expect(screen.getByRole("button", { name: `${family}: Answered` })).toBeInTheDocument();
    },
  };
}

async function surveyed(props: Partial<Parameters<typeof App>[0]>) {
  render(
    <App
      client={adapter}
      diagnosticClient={diagnostic}
      captureClient={capture}
      libraryClient={library}
      pollIntervalMs={60_000}
      {...props}
    />,
  );
  await screen.findByRole("button", { name: /^(Read|Прочитати)$/ });
  fireEvent.change(screen.getByLabelText(/^(Programme|Програма)$/), { target: { value: "L319" } });
  fireEvent.click(screen.getByRole("button", { name: /^(Survey modules|Оглянути модулі)$/ }));
  await screen.findByRole("button", { name: /^PCM: / });
}

describe("the page draws what has changed", () => {
  afterEach(() => {
    drawn.clear();
    resetParameterNames();
    setCurrentLanguage("en");
    window.localStorage.removeItem(LANGUAGE_STORAGE_KEY);
  });

  it("draws nothing of the live reading, nor of any other panel, for a module a check has asked", async () => {
    const { reads, session, answer } = car();
    await surveyed({ moduleReadClient: reads, sessionReportClient: session });
    fireEvent.click(screen.getByRole("button", { name: "Check all modules (4)" }));
    // The first module aside: with it the check begins and the report comes to exist.
    await answer("ABS");

    const untouched = [
      "LiveReadPanel",
      "CcfPanel",
      "StandardObdPanel",
      "PassportPanel",
      "MileagePanel",
      "BatteryPanel",
      "CapturePanel",
      "DiagnosticPanel",
      "LibraryPanel",
      "AdapterPanel",
      "VehicleCard",
      "BatteryCard",
      "ModuleDetails",
      "SessionPanel",
    ];
    const before = new Map(untouched.map((panel) => [panel, times(panel)]));
    for (const [panel, count] of before) expect(count, `${panel} is on the page`).toBeGreaterThan(0);
    const followed = ["NetworkMap", "FaultSummary", "ReportPanel"].map((panel) => [panel, times(panel)] as const);

    await answer("BCM");
    await answer("IPC");

    for (const [panel, count] of before) expect(times(panel), panel).toBe(count);
    // What a step does change is drawn once for it: the map and the list of
    // what was found with the answer, the report with its new count.
    for (const [panel, count] of followed) expect(times(panel) - count, panel).toBe(2);
    expect(screen.getByText(/3 module read/)).toBeInTheDocument();
    await answer("PCM");
  });

  it("draws nothing when a poll of the adapter finds it as it was", async () => {
    const discover = vi.fn(adapter.discover);
    await surveyed({ client: { ...adapter, discover }, pollIntervalMs: 10 });
    // What the survey itself still brings to the screen.
    await act(() => new Promise((resolve) => setTimeout(resolve, 50)));
    const before = new Map(drawn);
    const asked = discover.mock.calls.length;
    await waitFor(() => expect(discover.mock.calls.length).toBeGreaterThan(asked + 5));
    expect(drawn).toEqual(before);
  });

  it("draws the parameters again when their names arrive after the panel did", async () => {
    window.localStorage.setItem(LANGUAGE_STORAGE_KEY, "uk");
    let arrive: (names: Record<string, string>) => void = () => undefined;
    const names = new Promise<Record<string, string>>((resolve) => {
      arrive = resolve;
    });
    await surveyed({ parameterNameClient: { load: () => names } });
    expect(screen.getAllByText("Total distance").length).toBeGreaterThan(0);
    await act(async () => arrive({ "Total distance": "Загальний пробіг" }));
    expect(screen.queryByText("Total distance")).not.toBeInTheDocument();
    expect(screen.getAllByText("Загальний пробіг").length).toBeGreaterThan(0);
  });

  it("gives a panel one handler that always does what the page said last", () => {
    const pressed: number[] = [];
    let draws = 0;
    const Panel = steady(function Button({ onPress }: { label: string; onPress: () => void }) {
      draws += 1;
      return <button onClick={onPress}>press</button>;
    });
    function Page() {
      const [step, setStep] = useState(0);
      return (
        <>
          <button onClick={() => setStep((now) => now + 1)}>step</button>
          <Panel label="the same" onPress={() => pressed.push(step)} />
        </>
      );
    }
    render(<Page />);
    fireEvent.click(screen.getByText("press"));
    fireEvent.click(screen.getByText("step"));
    fireEvent.click(screen.getByText("step"));
    fireEvent.click(screen.getByText("press"));
    expect(pressed).toEqual([0, 2]);
    expect(draws).toBe(1);
  });
});
