import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { App } from "./App";
import { createEmptySnapshot, type AdapterClient, type AdapterSnapshot } from "./adapter";
import { createBatterySnapshot, type BatteryClient } from "./battery";
import { createDiagnosticSnapshot } from "./diagnostic";
import { createLibrarySnapshot, type LibraryClient, type VehicleDescription } from "./library";
import { createSessionReportSnapshot, type SessionReportSnapshot } from "./sessionReport";
import { createStandardObdSnapshot, type StandardObdClient } from "./standardObd";

/**
 * What the session holds is counted after every read that is recorded, of
 * whatever kind. Until 2026-12-19 a battery read or a standard OBD-II read by
 * itself left the report saying that nothing had been read, its buttons off,
 * and the session's own copy unwritten.
 */
const connected: AdapterSnapshot = {
  ...createEmptySnapshot(),
  state: "CONNECTED",
  selectedAdapterPort: "COM7",
  boardCommunication: "VERIFIED",
};
const adapter: AdapterClient = {
  getState: () => Promise.resolve(connected),
  discover: () => Promise.resolve(connected),
  connect: () => Promise.resolve(connected),
  connectBench: () => Promise.resolve(connected),
  disconnect: () => Promise.resolve(connected),
};
const library: LibraryClient = {
  getGenericIdentifiers: () => Promise.resolve([]),
  getLibrary: () => Promise.resolve({ ...createLibrarySnapshot(), state: "LOADED" }),
  loadDirectory: () => Promise.resolve(createLibrarySnapshot()),
  getCatalogue: () => Promise.resolve({ programmes: [] }),
  decodeVin: () => Promise.reject(new Error("not asked")),
  surveyVehicle: (vehicle: VehicleDescription) =>
    Promise.resolve({
      context: vehicle,
      modules: [],
      reachable: 0,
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

/** A core that records what it was asked to read, and the session that counts it. */
function car() {
  const held = { ...createSessionReportSnapshot(), mode: "real" } as SessionReportSnapshot;
  const autosave = vi.fn(() => Promise.resolve<string | null>("C:/Users/you/session.json"));
  const battery: BatteryClient = {
    getState: () => Promise.resolve(createBatterySnapshot()),
    start: () => Promise.resolve({ ...createBatterySnapshot(), state: "RUNNING", planned: 1 }),
    step: () => {
      held.batteryReads = 1;
      held.reportAvailable = true;
      return Promise.resolve({ ...createBatterySnapshot(), state: "FINISHED", planned: 1, asked: 1 });
    },
    finish: () => Promise.resolve(createBatterySnapshot()),
  };
  const obd: StandardObdClient = {
    getState: () => Promise.resolve(createStandardObdSnapshot()),
    read: (request) => {
      held.standardObdReads += 1;
      held.reportAvailable = true;
      return Promise.resolve({
        ...createStandardObdSnapshot(),
        state: "SUCCEEDED",
        kind: request.kind,
        dtcKind: "stored",
      });
    },
  };
  const getState = vi.fn(() => Promise.resolve({ ...held }));
  const session = { getState, getReportJson: () => Promise.resolve("{}"), autosave };
  return { battery, obd, session, autosave, getState };
}

async function page() {
  const read = car();
  render(
    <App
      client={adapter}
      diagnosticClient={diagnostic}
      libraryClient={library}
      batteryClient={read.battery}
      standardObdClient={read.obd}
      sessionReportClient={read.session}
      pollIntervalMs={60_000}
    />,
  );
  await waitFor(() => expect(screen.getByRole("button", { name: "Stored codes" })).toBeEnabled());
  // What the page asks for as it opens has come: a count made for that would
  // pass for one made after the read.
  await act(() => new Promise((resolve) => setTimeout(resolve, 50)));
  const save = screen.getByRole("button", { name: "Save session report" });
  expect(save).toBeDisabled();
  return { ...read, save };
}

describe("what the session holds", () => {
  afterEach(() => {
    window.localStorage.clear();
  });

  it("is counted after a standard OBD-II read by itself", async () => {
    const { save, autosave, getState } = await page();
    const before = getState.mock.calls.length;
    fireEvent.click(screen.getByRole("button", { name: "Stored codes" }));
    await waitFor(() => expect(save).toBeEnabled());
    expect(getState.mock.calls.length - before).toBe(1);
    expect(screen.getByRole("button", { name: "Print / save as PDF" })).toBeEnabled();
    expect(screen.getByText(/1 standard OBD-II read/)).toBeInTheDocument();
    await waitFor(() => expect(autosave).toHaveBeenCalledTimes(1));
  });

  it("is counted after a battery read by itself, when it ends and not before", async () => {
    const { save, autosave, getState } = await page();
    fireEvent.change(screen.getByLabelText("Programme"), { target: { value: "L319" } });
    const key = screen.getByRole("button", { name: "State of charge: not read" });
    await waitFor(() => expect(key).toBeEnabled());
    const before = getState.mock.calls.length;
    fireEvent.click(key);
    await waitFor(() => expect(save).toBeEnabled());
    await act(() => Promise.resolve());
    expect(getState.mock.calls.length - before).toBe(1);
    // The panel's own sentence counts five kinds of read, and this is none of them.
    expect(screen.getByText(/0 live read run\(s\)\. And also: Battery — 1\./)).toBeInTheDocument();
    await waitFor(() => expect(autosave).toHaveBeenCalledTimes(1));
  });
});
