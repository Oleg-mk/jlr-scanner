import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { App } from "./App";
import { createBenchSnapshot, type AdapterClient } from "./adapter";
import { createCcfSnapshot, type CcfClient, type CcfReadSnapshot } from "./ccf";
import { createDiagnosticSnapshot, type DiagnosticClient } from "./diagnostic";
import { setCurrentLanguage } from "./i18n";
import {
  createLibrarySnapshot,
  type LibraryClient,
  type ModuleSurveyEntry,
  type VehicleDescription,
} from "./library";
import { createMileageSnapshot, type MileageClient, type MileageSurveySnapshot } from "./mileage";
import { createModuleReadSnapshot, type DtcSummary, type ModuleReadClient, type ModuleReadRequest } from "./moduleRead";
import { createPassportSnapshot, type ModulePassportSnapshot, type PassportClient } from "./passport";

/**
 * A whole-car read whose result appears out of sight of its button says that
 * it has ended, and leads there (the first tester, 2026-12-17: after "Check
 * all modules" one had to scroll down to be sure it was complete).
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
  readableIdentifiers: [],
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
      modules: ["ABS", "BCM", "PCM"].map(module),
      reachable: 3,
      hypothesis: 0,
      unreachable: 0,
      message: "",
    }),
};

const code = (name: string): DtcSummary => ({
  code: name,
  failureType: "00",
  status: "08",
  description: `Words of ${name}`,
  descriptionScope: "module",
  failureTypeText: null,
  failureTypeTexts: {},
  descriptionTexts: {},
  descriptionDataTexts: {},
  help: [],
  helpTexts: {},
  helpNote: null,
  helpPending: false,
});

/** Modules that answer with these codes; one named in `gone` finds no cable. */
function car(codes: Record<string, string[]>, gone: string | null = null) {
  const held: Array<() => void> = [];
  const reads: ModuleReadClient & { hold: boolean; release: () => void } = {
    hold: false,
    release: () => held.splice(0).forEach((go) => go()),
    getState: () => Promise.resolve(createModuleReadSnapshot()),
    getReportJson: () => Promise.resolve("{}"),
    read: async ({ ecuFamily }: ModuleReadRequest) => {
      if (reads.hold) await new Promise<void>((go) => held.push(go));
      const base = { ...createModuleReadSnapshot(), ecuFamily, operation: "Read fault codes" };
      if (ecuFamily === gone) {
        return {
          ...base,
          state: "FAILED" as const,
          error: {
            category: "ADAPTER_NOT_FOUND" as const,
            message: "Adapter unavailable",
            technicalDetails: null,
            stage: "ADAPTER_VALIDATION" as const,
          },
        };
      }
      return {
        ...base,
        state: "SUCCEEDED" as const,
        responder: "0x7E8",
        dtcs: (codes[ecuFamily] ?? []).map(code),
      };
    },
  };
  return reads;
}

/** A run that the test moves: started, then whatever it is told to be. */
function run<Snapshot extends { state: string }>(idle: Snapshot, started: Snapshot) {
  const client = {
    now: idle,
    getState: () => Promise.resolve(structuredClone(client.now)),
    start: () => {
      client.now = started;
      return Promise.resolve(structuredClone(started));
    },
    step: () => Promise.resolve(structuredClone(client.now)),
    finish: () => {
      client.now = { ...client.now, state: "FINISHED" };
      return Promise.resolve(structuredClone(client.now));
    },
    getReportJson: () => Promise.resolve("{}"),
  };
  return client;
}

const mileageRun = () =>
  run<MileageSurveySnapshot>(createMileageSnapshot(), {
    ...createMileageSnapshot(),
    state: "RUNNING",
    planned: 41,
  });
const passportRun = () =>
  run<ModulePassportSnapshot>(createPassportSnapshot(), {
    ...createPassportSnapshot(),
    state: "RUNNING",
    planned: 654,
  });
const ccfRun = () =>
  run<CcfReadSnapshot>(createCcfSnapshot(), { ...createCcfSnapshot(), state: "RUNNING", planned: 2 });

/** One row of a passport, as a module of the car holds it. */
const partNumber: ModulePassportSnapshot["readings"][number] = {
  ecuFamily: "PCM",
  identifier: "0xF111",
  parameter: "ECU Core Assembly Number",
  state: "SUCCEEDED",
  value: "SYNTH-14C088-AB",
  routeId: "hs-can",
  routeValidation: "SYNTHETIC",
  rawResponseHex: null,
  negativeResponse: null,
  note: null,
  reason: null,
  catalogue: null,
};

const scrolledTo: string[] = [];
beforeEach(() => {
  scrolledTo.length = 0;
  Element.prototype.scrollIntoView = vi.fn(function (this: Element) {
    scrolledTo.push(this.className);
  });
});
afterEach(() => setCurrentLanguage("en"));

async function open({
  reads = car({}),
  mileage = mileageRun(),
  passport = passportRun(),
  ccf = ccfRun(),
}: {
  reads?: ModuleReadClient;
  mileage?: ReturnType<typeof mileageRun>;
  passport?: ReturnType<typeof passportRun>;
  ccf?: ReturnType<typeof ccfRun>;
} = {}) {
  render(
    <App
      client={adapter}
      diagnosticClient={diagnostic}
      libraryClient={library}
      moduleReadClient={reads}
      mileageClient={mileage as MileageClient}
      passportClient={passport as PassportClient}
      ccfClient={ccf as CcfClient}
      pollIntervalMs={60_000}
    />,
  );
  fireEvent.change(await screen.findByLabelText("Programme"), { target: { value: "SYNTHA" } });
  fireEvent.click(await screen.findByRole("button", { name: "Survey modules" }));
  await screen.findByRole("button", { name: /^PCM: / });
}

/** The configuration a check reads first comes to its end by itself. */
const configurationRead = (ccf: ReturnType<typeof ccfRun>) => {
  ccf.start = () => {
    ccf.now = { ...createCcfSnapshot(), state: "FINISHED", planned: 2, asked: 2, answered: 2 };
    return Promise.resolve(structuredClone(ccf.now));
  };
  return ccf;
};
const checkAll = () => fireEvent.click(screen.getByRole("button", { name: "Check all modules (3)" }));
/** The stop among the buttons of the whole-car reads; the live reading has one of its own. */
const stopKey = () =>
  waitFor(() =>
    within(document.querySelector<HTMLElement>(".network-map .key-row")!).getByRole("button", { name: "Stop" }),
  );
const noWindow = () => expect(screen.queryByRole("dialog")).toBeNull();
/** No window, also not a moment after the read is over. */
const noWindowComes = async () => {
  await act(() => new Promise((resolve) => setTimeout(resolve, 60)));
  noWindow();
};

describe("a read of the whole car that has ended", () => {
  it("says so after a check, with what it came to, and leads to the codes", async () => {
    await open({ reads: car({ ABS: ["C0035", "C0040"], BCM: ["B1250"] }), ccf: configurationRead(ccfRun()) });
    // The list put away by hand comes back when it is asked for.
    checkAll();
    const window = await screen.findByRole("dialog", { name: "The check is complete" });
    expect(within(window).getByText("3 of 3 modules answered.")).toBeInTheDocument();
    expect(within(window).getByText("Fault codes: 3, modules with codes: 2.")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Hide the codes" }));
    expect(screen.queryByText("Words of C0035")).toBeNull();

    const key = within(window).getByRole("button", { name: "Show the codes" });
    expect(key).toHaveFocus();
    fireEvent.click(key);
    noWindow();
    expect(scrolledTo).toEqual(["fault-summary"]);
    expect(await screen.findByText("Words of C0035")).toBeInTheDocument();
  });

  it("has nowhere to lead when nothing was found, and goes away on Escape", async () => {
    await open({ ccf: configurationRead(ccfRun()) });
    checkAll();
    const window = await screen.findByRole("dialog", { name: "The check is complete" });
    expect(within(window).getByText("No fault codes were found.")).toBeInTheDocument();
    expect(within(window).getAllByRole("button").map((key) => key.textContent)).toEqual(["Close"]);
    // The window listens for the key once it has taken the focus: pressed before that,
    // under a loaded processor, the key was nobody's (twice in the preflight, 2026-12-22).
    await waitFor(() => expect(within(window).getByRole("button", { name: "Close" })).toHaveFocus());
    fireEvent.keyDown(globalThis.window, { key: "Escape" });
    noWindow();
    expect(scrolledTo).toEqual([]);
  });

  it("says that the check stopped when the cable was gone", async () => {
    await open({ reads: car({ ABS: ["C0035"] }, "BCM"), ccf: configurationRead(ccfRun()) });
    checkAll();
    const window = await screen.findByRole("dialog", { name: "The check stopped" });
    expect(within(window).getByText("The cable was disconnected. 1 of 3 modules were asked.")).toBeInTheDocument();
    expect(within(window).getByRole("button", { name: "Show the codes" })).toBeInTheDocument();
  });

  /**
   * The button pressed the moment it is drawn, before React has run what it
   * runs after drawing. The car was remembered there, so the check took it for
   * another one and said nothing at its end - once in some hundred runs of the
   * test above, and always here (2026-12-19).
   */
  it("says so also when the check was begun the moment its button appeared", async () => {
    const pressed = new Promise<void>((done) => {
      const look = new MutationObserver(() => {
        const key = screen.queryByRole("button", { name: "Check all modules (3)" });
        if (key === null || (key as HTMLButtonElement).disabled) return;
        look.disconnect();
        key.click();
        done();
      });
      look.observe(document.body, { childList: true, subtree: true, attributes: true, characterData: true });
    });
    await open({ reads: car({ ABS: ["C0035"] }), ccf: configurationRead(ccfRun()) });
    await pressed;
    expect(await screen.findByRole("dialog", { name: "The check is complete" })).toBeInTheDocument();
  });

  it("is no news to the person who stopped the check", async () => {
    const reads = car({ ABS: ["C0035"] });
    reads.hold = true;
    await open({ reads, ccf: configurationRead(ccfRun()) });
    checkAll();
    fireEvent.click(await screen.findByRole("button", { name: "Stop after this module (0/3)" }));
    reads.hold = false;
    reads.release();
    await screen.findByRole("button", { name: "Check all modules (3)" });
    await screen.findByText("Words of C0035");
    await noWindowComes();
  });

  it("says so after the mileage, the passports and the configuration, and leads to each", async () => {
    const mileage = mileageRun();
    const passport = passportRun();
    const ccf = ccfRun();
    await open({ mileage, passport, ccf });

    fireEvent.click(screen.getByRole("button", { name: "Mileage" }));
    await stopKey();
    noWindow();
    mileage.now = { ...mileage.now, state: "FINISHED", asked: 41, answered: 40, highest: 123_456, unit: "km", highestModule: "IPC" };
    let window = await screen.findByRole("dialog", { name: "The mileage is read" });
    expect(within(window).getByText("41 of 41 module reads, 40 answered")).toBeInTheDocument();
    expect(within(window).getByText(/^The highest reading on this car: 123.456 km, from IPC$/)).toBeInTheDocument();
    fireEvent.click(within(window).getByRole("button", { name: "Show the mileage" }));

    fireEvent.click(screen.getByRole("button", { name: "Module passports" }));
    await stopKey();
    passport.now = { ...passport.now, state: "FINISHED", asked: 654, answered: 650, modules: 32 };
    window = await screen.findByRole("dialog", { name: "The module passports are read" });
    expect(
      within(window).getByText("654 of 654 identifier reads over 32 modules, 650 answered"),
    ).toBeInTheDocument();
    fireEvent.click(within(window).getByRole("button", { name: "Show the passports" }));

    fireEvent.click(screen.getByRole("button", { name: "Configuration (CCF)" }));
    await stopKey();
    ccf.now = { ...ccf.now, state: "FINISHED", asked: 2, answered: 2 };
    window = await screen.findByRole("dialog", { name: "The configuration is read" });
    fireEvent.click(within(window).getByRole("button", { name: "Show the configuration" }));

    noWindow();
    expect(scrolledTo).toEqual(["mileage-panel", "passport-panel", "ccf-panel"]);
  });

  /**
   * The passports of a car are some 650 rows, its configuration 1,200. They
   * came open by themselves and stood between the map and all below it; they
   * wait now, closed, until this window or their own key is asked for them.
   */
  it("opens the passports, which wait closed, when it is asked for them", async () => {
    const passport = passportRun();
    await open({ passport });
    fireEvent.click(screen.getByRole("button", { name: "Module passports" }));
    await stopKey();
    passport.now = { ...passport.now, state: "FINISHED", asked: 1, answered: 1, modules: 1, readings: [partNumber] };
    const window = await screen.findByRole("dialog", { name: "The module passports are read" });
    expect(screen.queryByText("SYNTH-14C088-AB")).toBeNull();
    expect(screen.getByRole("button", { name: "Show the passports of 1 module(s)" })).toBeInTheDocument();
    fireEvent.click(within(window).getByRole("button", { name: "Show the passports" }));
    expect(await screen.findByText("SYNTH-14C088-AB")).toBeInTheDocument();
    expect(scrolledTo).toEqual(["passport-panel"]);
  });

  /** A tester looked for them for minutes: no key and no step led there (2026-12-20). */
  it("has beside it a key and a step that lead to the live readings", async () => {
    await open({});
    fireEvent.click(screen.getByRole("button", { name: "Live readings" }));
    fireEvent.click(screen.getByRole("button", { name: /Watch live readings/ }));
    expect(scrolledTo).toEqual(["live-read-panel", "live-read-panel"]);
    expect(screen.getByRole("heading", { name: "Live readings" })).toBeInTheDocument();
  });

  it("is no news to the person who stopped one of them either", async () => {
    const mileage = mileageRun();
    await open({ mileage });
    fireEvent.click(screen.getByRole("button", { name: "Mileage" }));
    fireEvent.click(await stopKey());
    await screen.findByRole("button", { name: "Mileage" });
    await noWindowComes();
  });

  it("says why a read was refused, as its panel says it out of sight", async () => {
    const ccf = ccfRun();
    ccf.start = () => {
      ccf.now = {
        ...createCcfSnapshot(),
        error: {
          category: "UNSUPPORTED_VEHICLE_PROFILE",
          message: "The configuration of this car is not read",
          technicalDetails: null,
          stage: "PREPARATION",
        },
      };
      return Promise.resolve(structuredClone(ccf.now));
    };
    await open({ ccf });
    fireEvent.click(screen.getByRole("button", { name: "Configuration (CCF)" }));
    const window = await screen.findByRole("dialog", { name: "The configuration was not read" });
    expect(within(window).getByText("The configuration of this car is not read")).toBeInTheDocument();
  });

  it("says nothing of a check whose car was changed for another meanwhile", async () => {
    const reads = car({ ABS: ["C0035"] });
    reads.hold = true;
    await open({ reads, ccf: configurationRead(ccfRun()) });
    checkAll();
    await screen.findByRole("button", { name: "Stop after this module (0/3)" });
    fireEvent.click(screen.getByRole("button", { name: "Survey modules" }));
    await waitFor(() => expect(screen.getByRole("button", { name: "Survey modules" })).toBeEnabled());
    reads.hold = false;
    reads.release();
    await screen.findByRole("button", { name: "Check all modules (3)" });
    await noWindowComes();
  });
});
