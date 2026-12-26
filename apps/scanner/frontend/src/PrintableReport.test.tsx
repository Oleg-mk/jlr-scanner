import { render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { PrintableReport } from "./components/PrintableReport";
import { LANGUAGE_STORAGE_KEY, setCurrentLanguage, t } from "./i18n";
import { REPORT_STYLES, buildReport, maskTail, type SessionBundle } from "./printableReport";

/**
 * The readable report (ADR-0031): the session as a document, every section
 * saying what its values are worth, no verdict anywhere, and the VIN and the
 * adapter's serial masked when the tester asks.
 */
function bundle(partial: Partial<SessionBundle> = {}): SessionBundle {
  return {
    application_version: "0.9.8",
    application_build: "a1b2c3d",
    session_mode: "real",
    saved_unix_ms: 1_788_480_000_000,
    adapter: {
      adapter: {
        name: "MongoosePro JLR",
        port: "COM3",
        serialNumber: "MJ1234567890",
        backend: "mongoose-jlr",
      },
    },
    library: {
      state: "LOADED",
      manifestsLoaded: 6515,
      sources: 6564,
      records: 355_112,
      issue: { issuedTo: "Oleg", issueCode: "D9C9-6B50", validUntil: "2026-10-12" },
    },
    survey: {
      context: { vehicleProgram: "X250", modelYear: 2010, yearBreakpoint: "MY10" },
      modules: [
        {
          ecuFamily: "PCM",
          logicalNetwork: "PT_HSCAN",
          protocol: "ISO14229",
          requestId: "0x7E0",
          identifierRead: { status: "REACHABLE", reasons: [] },
          dtcRead: { status: "REACHABLE", reasons: [] },
        },
        {
          ecuFamily: "SASM",
          logicalNetwork: "DS2",
          protocol: "DS2",
          requestId: "0x72",
          identifierRead: {
            status: "HYPOTHESIS",
            reasons: ["the adapter has not opened a K-line yet"],
          },
          dtcRead: { status: "HYPOTHESIS", reasons: [] },
        },
      ],
      reachable: 1,
      hypothesis: 1,
      unreachable: 0,
      message: "2 modules known: 1 reachable over the adapter, 1 on a hypothesised route, 0 not",
    },
    module_reads: [
      {
        ecuFamily: "PCM",
        operation: "READ_DTC_INFORMATION",
        routeValidation: "SOURCE_BACKED",
        decodedResult: "P0300, P0301",
        actualResponder: "0x7E8",
        timestampUnixMs: 1_788_479_000_000,
      },
      {
        // A module that did not answer: the row keeps its name and says why.
        ecuFamily: "ABS",
        operation: "READ_DTC_INFORMATION",
        routeValidation: "SOURCE_BACKED",
        decodedResult: null,
        actualResponder: null,
        timestampUnixMs: 1_788_479_001_000,
        errorMessage: "CAN connection failed: cOutboundData failed with device status 0x00000100",
      },
    ],
    battery_reads: [
      {
        route_validation: "SOURCE_BACKED",
        readings: [
          {
            ecuFamily: "BCM",
            identifier: "0x4028",
            parameter: "Vehicle Battery Estimated State of Charge",
            value: "78",
            unit: "pct",
          },
        ],
      },
    ],
    ...partial,
  };
}

afterEach(() => {
  window.localStorage.removeItem(LANGUAGE_STORAGE_KEY);
  setCurrentLanguage("en");
});

describe("the readable report", () => {
  it("shows the car, the library, the modules and every read, each with what it is worth", () => {
    render(<PrintableReport report={buildReport(bundle(), t, false)} />);

    expect(screen.getByRole("heading", { name: "Diagnostic session report" })).toBeVisible();
    expect(screen.getByText(/ProwlOne 0\.9\.8/)).toBeVisible();
    // The car and the library it was read with.
    expect(screen.getByText("X250")).toBeVisible();
    expect(screen.getByText("D9C9-6B50")).toBeVisible();
    // The modules, with the reason beside the one that is a hypothesis.
    expect(screen.getByText(/the adapter has not opened a K-line yet/)).toBeVisible();
    // The reads: the answer, and the reason where there was none.
    expect(screen.getByText("P0300, P0301")).toBeVisible();
    expect(screen.getByText("ABS")).toBeVisible();
    expect(
      screen.getByText("CAN connection failed: cOutboundData failed with device status 0x00000100"),
    ).toBeVisible();
    expect(screen.getByText("78 %")).toBeVisible();
    // What the values are worth, said in the document and not only on screen.
    expect(screen.getAllByText("SOURCE_BACKED").length).toBeGreaterThan(0);
    expect(
      screen.getByText(/nothing in it is vehicle-confirmed by being here/),
    ).toBeVisible();
  });

  it("names the codes a read of a module brought, and says how each stands", () => {
    const code = {
      code: "B1A85",
      failureType: "96",
      status: "2E",
      description: "Synthetic light sensor",
      descriptionScope: "module",
      failureTypeText: "Component internal failure",
      failureTypeTexts: {},
      descriptionTexts: {},
      descriptionDataTexts: {},
      help: [],
      helpTexts: {},
      helpNote: null,
      helpPending: false,
    };
    const read = (ecuFamily: string, more: object) => ({
      ecuFamily,
      operation: "Read fault codes",
      routeValidation: "SOURCE_BACKED",
      timestampUnixMs: 1_788_479_000_000,
      ...more,
    });
    render(
      <PrintableReport
        report={buildReport(
          bundle({
            module_reads: [
              read("IPC", {
                decodedResult: "2 fault code(s), availability mask 0x7F",
                faultCodes: [code, { ...code, code: "U3003", failureType: "", status: "09", description: null }],
              }),
              read("ABS", { decodedResult: "0 fault code(s), availability mask 0x7F", faultCodes: [] }),
              // A file written before the record named them.
              read("TCM", { decodedResult: "1 fault code(s), availability mask 0x7F" }),
            ],
          }),
          t,
          false,
        )}
      />,
    );

    expect(
      screen.getByText(
        "B1A85-96 Synthetic light sensor, Component internal failure (Confirmed); " +
          "U3003 Component internal failure (Present now)",
      ),
    ).toBeVisible();
    expect(screen.getByText("no fault codes")).toBeVisible();
    expect(screen.getByText("1 fault code(s), availability mask 0x7F")).toBeVisible();
  });

  it("prints beside a mileage how it was set against the car's own counts (ADR-0024, amended 2026-12-05)", () => {
    const report = buildReport(
      bundle({
        mileage_surveys: [
          {
            route_validation: "SOURCE_BACKED",
            readings: [
              { ecuFamily: "BCM", parameter: "Total distance", value: "150134", unit: "km" },
              {
                ecuFamily: "ABS",
                parameter: "Total distance",
                value: "150134",
                unit: "km",
                note: "the same count as 18 other module(s); SDD's data scales it to 15013.4 km for this module; shown as the others read it",
              },
            ],
          },
        ],
      }),
      t,
      false,
    );
    render(<PrintableReport report={report} />);
    expect(
      screen.getByText(/SDD's data scales it to 15013\.4 km for this module; shown as the others read it\)/),
    ).toBeVisible();
  });

  it("prints a battery value for what it is, with SDD's name beside ours where the two differ", () => {
    // ADR-0030, amended 2026-12-15: on paper too, a sound battery is not
    // told that it has lost its charge.
    const report = buildReport(
      bundle({
        battery_reads: [
          {
            route_validation: "SOURCE_BACKED",
            readings: [
              {
                ecuFamily: "BCM",
                identifier: "0x402E",
                parameter: "Vehicle Battery - Amp Hour Charge Loss",
                value: "3.20",
                unit: "Ah",
              },
              {
                ecuFamily: "BCM",
                identifier: "0x4027",
                parameter: "Vehicle battery  -  Time in service",
                value: "1287",
                unit: "Day",
              },
              {
                ecuFamily: "BCM",
                identifier: "0x401E",
                parameter: "Cumulative Battery Charge - Ignition On",
                value: "41.3",
                unit: "x90Ah",
              },
            ],
          },
        ],
      }),
      t,
      false,
    );
    const battery = report.sections.find((section) => section.id === "battery-0");
    expect(battery?.rows).toEqual([
      [
        "BCM",
        "Battery charge input before the pre-delivery inspection (PDI) (SDD: Vehicle Battery - Amp Hour Charge Loss)",
        "3.20 A·h",
      ],
      ["BCM", "Vehicle battery  -  Time in service", "1287 days"],
      ["BCM", "Cumulative Battery Charge - Ignition On", "41.3 × 90 A·h"],
    ]);
  });

  it("carries no style of its own in the page: the application's policy allows none inline", () => {
    // The window's content security policy is `style-src 'self'`: a style
    // element rendered into the page would be refused and the report would
    // lose its face. The styles are a file - the stylesheet takes it in for
    // the screen, and a saved page gets the same text in its head.
    const { container } = render(<PrintableReport report={buildReport(bundle(), t, false)} />);
    expect(container.querySelector("style")).toBeNull();
    expect(container.querySelector("[style]")).toBeNull();
    expect(REPORT_STYLES).toContain(".print-report h1");
  });

  it("says a bench session is a bench session, on every table and across the head", () => {
    const report = buildReport(
      bundle({ session_mode: "bench", bench_scenario: 3 }),
      t,
      false,
    );
    render(<PrintableReport report={report} />);
    expect(screen.getByText(/BENCH SESSION/)).toBeVisible();
    expect(screen.getByText(/Scenario 3/)).toBeVisible();
    for (const worth of screen.getAllByText("SYNTHETIC")) {
      expect(worth).toBeVisible();
    }
    expect(screen.queryByText("SOURCE_BACKED")).toBeNull();
  });

  it("masks the adapter's serial when the tester asks, and leaves the bundle alone", () => {
    const source = bundle();
    const masked = buildReport(source, t, true);
    render(<PrintableReport report={masked} />);
    expect(screen.getByText(/•+7890/)).toBeVisible();
    expect(screen.queryByText("MJ1234567890")).toBeNull();
    // The bundle itself is untouched: masking is a property of the document.
    expect(source.adapter?.adapter?.serialNumber).toBe("MJ1234567890");
    expect(maskTail("SALVA2BG9FH123456")).toBe("•••••••••••••3456");
    expect(maskTail("ABC")).toBe("ABC");
  });

  it("masks the VIN wherever a module wrote it, as letters and as bytes", () => {
    // 2026-12-19: a tester's masked report showed his whole VIN among the rows
    // of the car's configuration. A passport and a read of the identifier hold
    // it too, and on a Mac the adapter's serial is part of its port's name.
    const vin = "SALVA2BG9FH123456";
    const bytes = [...vin].map((letter) => letter.charCodeAt(0).toString(16).toUpperCase()).join(" ");
    const source = bundle({
      adapter: {
        adapter: {
          name: "MongoosePro JLR",
          port: "/dev/cu.usbmodemMJ1234567890",
          serialNumber: "MJ1234567890",
          backend: "mongoose-jlr",
        },
      },
      module_reads: [
        {
          ecuFamily: "PCM",
          operation: "Read identifier 0xF190",
          decodedResult: `identifier 0xF190: ${bytes} (17 bytes)`,
        },
        {
          ecuFamily: "PCM",
          operation: "Read identifier 0xF188",
          decodedResult: "identifier 0xF188: 39 58 32 33 2D 31 34 43 32 30 34 2D 41 42 00 00 00 00 (18 bytes)",
        },
        { ecuFamily: "ABS", operation: "Identification", decodedResult: `identification: "${vin}" (17 bytes)` },
      ],
      module_passports: [
        {
          readings: [
            { ecuFamily: "IPC", identifier: "0xF190", parameter: "Vehicle Identification Number", value: vin },
            { ecuFamily: "IPC", identifier: "0xF188", parameter: "Software number", value: "9X23-14C204-AB" },
          ],
        },
      ],
      ccf_reads: [
        {
          readings: [
            {
              ecuFamily: "BCM",
              parameter: "PARAM_CCF_VIN",
              groupTitleEn: "Vehicle identification number",
              titleEn: "",
              valueEn: vin,
              display: true,
            },
            {
              ecuFamily: "BCM",
              parameter: "PARAM_GEARBOX",
              groupTitleEn: "Transmission",
              titleEn: "Gearbox",
              valueEn: "AUTOMATICGEARBOXX",
              display: true,
            },
          ],
        },
      ],
    });
    const open = JSON.stringify(buildReport(source, t, false));
    expect(open).toContain(vin);
    expect(open).toContain(bytes);
    expect(open).toContain("/dev/cu.usbmodemMJ1234567890");

    const masked = buildReport(source, t, true);
    const said = JSON.stringify(masked);
    expect(said).not.toContain(vin);
    expect(said).not.toContain(bytes);
    expect(said).not.toContain(bytes.slice(0, 20));
    expect(said).not.toContain("MJ1234567890");
    // The last four stay, in either writing, as the panel promises.
    const rows = masked.sections.flatMap((section) => section.rows);
    expect(rows).toContainEqual([
      "Vehicle identification number",
      "PARAM_CCF_VIN",
      "•••••••••••••3456",
      "BCM",
    ]);
    expect(said).toContain(`identifier 0xF190: ${"•• ".repeat(13)}33 34 35 36 (17 bytes)`);
    expect(masked.adapter[1][1]).toBe("/dev/cu.usbmodem••••••••7890");
    // What is no VIN stays as it was read: a part number in either writing, a word.
    expect(said).toContain("9X23-14C204-AB");
    expect(said).toContain("39 58 32 33 2D 31 34 43 32 30 34 2D 41 42 00 00 00 00");
    expect(said).toContain("AUTOMATICGEARBOXX");
  });

  it("draws no conclusion of its own", () => {
    render(<PrintableReport report={buildReport(bundle(), t, false)} />);
    const document = screen.getByRole("article");
    expect(document.textContent ?? "").not.toMatch(
      /\b(healthy|faulty|good condition|needs replacing|recommend|urgent|critical)\b/i,
    );
  });

  it("says so when the session recorded nothing", () => {
    const empty = buildReport(
      { application_version: "0.9.8", session_mode: "real" },
      t,
      false,
    );
    expect(empty.empty).toBe(true);
    render(<PrintableReport report={empty} />);
    expect(screen.getByText("This session recorded nothing yet.")).toBeVisible();
  });

  it("words the document in the interface's language", () => {
    setCurrentLanguage("uk");
    render(<PrintableReport report={buildReport(bundle(), t, false)} />);
    expect(screen.getByRole("heading", { name: "Звіт діагностичного сеансу" })).toBeVisible();
    expect(screen.getByRole("heading", { name: "Автомобіль" })).toBeVisible();
  });
});
