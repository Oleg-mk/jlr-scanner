import { invoke } from "@tauri-apps/api/core";
import { hasTauriRuntime, saveTextFile } from "./files";
import { parameterNote } from "./i18n";
import { dtcStateWords, type DtcSummary } from "./moduleRead";
import { saidOtherwise } from "./parameterNames";
import reportStyles from "./printReport.css?raw";
import { withUnit } from "./units";
import { refusalText } from "./refusals";

/**
 * The readable report (ADR-0031): the session bundle turned into a document
 * a person reads, prints, or saves as a web page any browser turns into a
 * PDF.
 *
 * It is a rendering and not a record. The bundle stays the evidence; this
 * shows the same session in prose and tables, in the language the interface
 * is in, and says on every section what its values are worth.
 */

/** What the bundle holds, as far as the document reads it. */
export interface SessionBundle {
  application_version?: string;
  application_build?: string;
  session_mode?: string;
  bench_scenario?: number | null;
  session_started_unix_ms?: number;
  saved_unix_ms?: number;
  adapter?: {
    adapter?: {
      name?: string;
      port?: string;
      serialNumber?: string | null;
      backend?: string;
      /** The Windows service that held the cable: usbser, or SDD's dtmonpro (ADR-0041). */
      driver?: string | null;
    } | null;
  } | null;
  library?: {
    state?: string;
    manifestsLoaded?: number;
    manifestsFailed?: number;
    sources?: number;
    records?: number;
    issue?: { issuedTo?: string; issueCode?: string; validUntil?: string } | null;
  } | null;
  survey?: {
    context?: VehicleContext;
    modules?: SurveyModule[];
    reachable?: number;
    hypothesis?: number;
    unreachable?: number;
    message?: string;
  } | null;
  captures?: unknown[];
  module_reads?: ModuleRead[];
  calibration_reads?: unknown[];
  standard_obd_reads?: unknown[];
  live_read_runs?: LiveRun[];
  mileage_surveys?: MileageSurvey[];
  module_passports?: PassportRun[];
  ccf_reads?: CcfRun[];
  battery_reads?: BatteryRun[];
  /** The clears of fault codes (ADR-0036): each with what it erased. */
  dtc_clears?: DtcClearRecord[];
  /** The routine runs (ADR-0036, step 2): the self tests, with their results as bytes. */
  routine_runs?: RoutineRunRecord[];
  /** The modules behind a gateway (ADR-0036, 2026-12-17), one record per run. */
  sub_network_reads?: SubNetworkRunRecord[];
}

interface SubNetworkRunRecord {
  route_validation?: string;
  /** Why the run ended before its last module. */
  ended_early?: { message?: string } | null;
  modules?: Array<{
    ecu_family?: string;
    gateway?: string;
    outcome?: string;
    refusal?: string | null;
    part_number?: string | null;
    told_apart?: boolean;
    fault_codes?: Array<{ code?: string; failure_type?: string }>;
    negative_response?: string | null;
    recorded_unix_ms?: number;
  }>;
}

interface RoutineRunRecord {
  ecu_family?: string;
  test_name?: string;
  state?: string;
  result_hex?: string | null;
  /** What the module's own result says, where SDD asks for one (2026-12-19). */
  verdict?: "PASSED" | "FAILED" | "ABORTED" | null;
  refusal?: string | null;
  route_validation?: string;
  elapsed_ms?: number;
  timestamp_unix_ms?: number;
  /** The module's codes read again once the run had ended; null where it was not read. */
  codes_after?: Array<{ code?: string }> | null;
  /** The codes after the run that were not there before: what the test logged. */
  codes_found?: Array<{ code?: string }>;
}

interface DtcClearRecord {
  ecu_family?: string;
  state?: string;
  session?: string | null;
  route_validation?: string;
  refusal?: string | null;
  codes_before?: Array<{ code?: string }>;
  codes_after?: Array<{ code?: string }> | null;
  timestamp_unix_ms?: number;
}

interface VehicleContext {
  vehicleProgram?: string;
  modelYear?: number | null;
  powertrain?: string | null;
  variant?: string | null;
  market?: string | null;
  yearBreakpoint?: string | null;
}

interface SurveyModule {
  ecuFamily?: string;
  name?: string | null;
  logicalNetwork?: string | null;
  protocol?: string | null;
  requestId?: string | null;
  routeValidation?: string;
  identifierRead?: { status?: string; reasons?: string[] };
  dtcRead?: { status?: string; reasons?: string[] };
}

/**
 * A module read as the shell records it: the `ModuleReadReport` contract,
 * whose keys are camel case. The first real-car report (2026-11-12) printed
 * every one of its 39 reads as a row of dashes because this reader asked
 * for snake-case keys the record never had; the test fixture had the same
 * keys and so saw nothing wrong.
 */
interface ModuleRead {
  ecuFamily?: string;
  operation?: string;
  vehicle?: VehicleContext;
  routeValidation?: string;
  decodedResult?: string | null;
  /** The codes a read of them brought; a file from before 1.2.29 has none. */
  faultCodes?: DtcSummary[] | null;
  actualResponder?: string | null;
  timestampUnixMs?: number;
  /** Why the read brought nothing, in words, when it brought nothing. */
  errorMessage?: string | null;
}

interface LiveRun {
  started_unix_ms?: number;
  rounds?: number;
  samples?: unknown[];
  set?: Array<{ ecu_family?: string; identifier?: string; reads?: number }>;
  route_validation?: string;
}

interface MileageSurvey {
  readings?: Array<{
    ecuFamily?: string;
    parameter?: string;
    value?: string | null;
    unit?: string | null;
    /** What the survey says of a reading it set against the car's own counts (ADR-0024, amended 2026-12-05). */
    note?: string | null;
    routeValidation?: string;
  }>;
  route_validation?: string;
}

interface PassportRun {
  readings?: Array<{
    ecuFamily?: string;
    identifier?: string;
    parameter?: string;
    value?: string | null;
    routeValidation?: string;
    /** What JLR's catalogue names for this number (ADR-0033). */
    catalogue?: CatalogueLine | null;
  }>;
  /** The modules that kept silent and were not asked for the rest. */
  silent?: string[];
  route_validation?: string;
}

interface CatalogueLine {
  state?: string;
  expected?: string | null;
  partType?: string | null;
  dated?: string | null;
}

interface CcfRun {
  readings?: Array<{
    ecuFamily?: string;
    parameter?: string;
    groupTitleEn?: string;
    titleEn?: string;
    valueEn?: string | null;
    display?: boolean;
    routeValidation?: string;
  }>;
  master_module?: string | null;
  route_validation?: string;
}

interface BatteryRun {
  readings?: Array<{
    ecuFamily?: string;
    identifier?: string;
    parameter?: string;
    role?: string;
    value?: string | null;
    unit?: string | null;
    routeValidation?: string;
  }>;
  route_validation?: string;
}

/**
 * A battery value's name on paper: SDD's own, as every name in the document
 * is. Where SDD's says another thing than the value is, our words come first
 * and SDD's stand beside them (ADR-0030, amended 2026-12-15): the sheet may be
 * all its reader ever sees of the session.
 */
function batteryName(parameter: string | undefined): string {
  const ours = saidOtherwise(parameter ?? "");
  return ours === null ? text(parameter) : `${ours} (SDD: ${parameter})`;
}

/**
 * The codes a read brought, each by its name and how it stands: a tester's
 * report said "1 fault code(s)" of a module and not which (2026-12-26). In
 * SDD's English, as every name in the document is.
 */
function namedCodes(
  codes: DtcSummary[],
  t: (key: string, values?: Record<string, string | number>) => string,
): string {
  if (codes.length === 0) return t("no fault codes");
  return codes
    .map((dtc) => {
      const code = dtc.failureType === "" ? dtc.code : `${dtc.code}-${dtc.failureType}`;
      const says = [dtc.description, dtc.failureTypeText].filter((words) => words !== null).join(", ");
      return [code, says, `(${t(dtcStateWords(dtc).word)})`].filter((part) => part !== "").join(" ");
    })
    .join("; ");
}

/** Which driver held the cable, in the words the adapter panel uses (ADR-0041). */
function driverWords(
  driver: string | null,
  port: string | null,
  t: (key: string, values?: Record<string, string | number>) => string,
): string {
  if (driver === "dtmonpro") return t("On SDD's own driver (Drew Technologies)");
  if (driver === "usbser") return t("On Windows's serial driver, {port}", { port: port ?? "—" });
  return text(driver);
}

/** One table of the document: a heading, its rows, and what they are worth. */
export interface ReportSection {
  id: string;
  title: string;
  worth: string;
  columns: string[];
  rows: string[][];
  /** Said under the table when the section needs a caveat of its own. */
  note?: string;
}

export interface PrintableReport {
  bench: boolean;
  benchScenario: number | null;
  applicationVersion: string;
  applicationBuild: string;
  savedAt: string;
  vehicle: Array<[string, string]>;
  library: Array<[string, string]>;
  adapter: Array<[string, string]>;
  survey: ReportSection | null;
  sections: ReportSection[];
  /** Nothing recorded at all: the document says so rather than pretending. */
  empty: boolean;
}

/** The last four characters only, for a VIN or a serial the tester masks. */
export function maskTail(value: string): string {
  const text = value.trim();
  if (text.length <= 4) return text;
  return `${"•".repeat(Math.min(text.length - 4, 13))}${text.slice(-4)}`;
}

/**
 * A VIN as a line of the document may hold it: seventeen characters of the
 * VIN's own alphabet, which has no I, O and Q, at least one of them a digit.
 * Any token of that shape is taken for one: a line hidden for nothing costs
 * less than a VIN left to read.
 */
const VIN_TEXT = /\b(?=[A-Z]*[0-9])[A-HJ-NPR-Z0-9]{17}\b/g;

/** Seventeen bytes or more on end, as a read of one identifier prints them. */
const BYTE_RUN = /\b[0-9A-F]{2}(?: [0-9A-F]{2}){16,}\b/g;

/** Where a VIN stands among the bytes of one run, its bytes but the last four hidden. */
function withoutVinBytes(run: string): string {
  const bytes = run.split(" ");
  const letters = bytes.map((byte) => String.fromCharCode(Number.parseInt(byte, 16))).join("");
  for (const found of letters.matchAll(/(?=([A-HJ-NPR-Z0-9]{17}))/g)) {
    for (let at = found.index; at < found.index + 13; at += 1) bytes[at] = "••";
  }
  return bytes.join(" ");
}

/**
 * The document with the VIN and the adapter's serial hidden wherever they
 * stand (ADR-0031, decision 4). One pass over every line of it, rather than a
 * mask at each place known to hold one: on 2026-12-19 a tester's masked report
 * showed the whole VIN among the rows of the car's configuration, and a module
 * passport or a read of one identifier would have shown it too.
 */
function maskReport(report: PrintableReport, serial: string | null): PrintableReport {
  const line = (text: string): string => {
    const known = serial === null ? text : text.split(serial).join(maskTail(serial));
    return known.replace(VIN_TEXT, maskTail).replace(BYTE_RUN, withoutVinBytes);
  };
  const facts = (rows: Array<[string, string]>) =>
    rows.map(([label, value]): [string, string] => [label, line(value)]);
  const section = (part: ReportSection): ReportSection => ({
    ...part,
    worth: line(part.worth),
    rows: part.rows.map((row) => row.map(line)),
    ...(part.note === undefined ? {} : { note: line(part.note) }),
  });
  return {
    ...report,
    vehicle: facts(report.vehicle),
    library: facts(report.library),
    adapter: facts(report.adapter),
    survey: report.survey === null ? null : section(report.survey),
    sections: report.sections.map(section),
  };
}

/**
 * One comparison in a printed row (ADR-0033). Four states and no verdict,
 * the same four the panel shows.
 */
function catalogueText(
  comparison: CatalogueLine | null | undefined,
  t: (key: string, values?: Record<string, string | number>) => string,
): string {
  if (!comparison) return "—";
  switch (comparison.state) {
    case "AGREES":
      return t("the same number");
    case "DIFFERS":
      return `${t("the catalogue names")} ${comparison.expected ?? ""}`.trim();
    case "NOT_NAMED":
      return t("the catalogue names no part here");
    case "NO_ASSEMBLY":
      return t("the catalogue does not carry this assembly");
    default:
      return "—";
  }
}

function stamp(unixMs: number | undefined): string {
  if (unixMs === undefined || unixMs === 0) return "—";
  return new Date(unixMs).toLocaleString();
}

function text(value: string | null | undefined, fallback = "—"): string {
  const trimmed = (value ?? "").toString().trim();
  return trimmed === "" ? fallback : trimmed;
}

/**
 * Build the document from the bundle. `mask` hides the VIN and the
 * adapter's serial in this rendering only: the bundle is untouched
 * (ADR-0031, decision 4).
 */
export function buildReport(
  bundle: SessionBundle,
  translate: (key: string, values?: Record<string, string | number>) => string,
  mask: boolean,
): PrintableReport {
  const t = translate;
  const bench = (bundle.session_mode ?? "real") === "bench";
  const worthOf = (value: string | undefined | null): string =>
    bench ? "SYNTHETIC" : text(value, "—");

  const context =
    bundle.survey?.context ?? bundle.module_reads?.[0]?.vehicle ?? ({} as VehicleContext);
  const vehicle: Array<[string, string]> = [
    [t("Programme"), text(context.vehicleProgram)],
    [t("Model year"), context.modelYear === null || context.modelYear === undefined ? "—" : String(context.modelYear)],
    [t("Breakpoint"), text(context.yearBreakpoint)],
    [t("Powertrain"), text(context.powertrain)],
    [t("Market"), text(context.market)],
  ];

  const issue = bundle.library?.issue ?? null;
  const library: Array<[string, string]> = [
    [t("Manifests"), String(bundle.library?.manifestsLoaded ?? 0)],
    [t("Records"), String(bundle.library?.records ?? 0)],
    [t("Sources"), String(bundle.library?.sources ?? 0)],
    [t("Issued to"), text(issue?.issuedTo)],
    [t("Issue code"), text(issue?.issueCode)],
    [t("Valid until"), text(issue?.validUntil)],
  ];

  const info = bundle.adapter?.adapter ?? null;
  const serial = text(info?.serialNumber);
  const adapter: Array<[string, string]> = [
    [t("Adapter"), text(info?.name)],
    [t("Port"), text(info?.port)],
    [t("Driver"), driverWords(info?.driver ?? null, info?.port ?? null, t)],
    [t("Serial number"), serial],
    [t("Backend"), text(info?.backend)],
  ];

  const survey: ReportSection | null =
    bundle.survey === null || bundle.survey === undefined
      ? null
      : {
          id: "survey",
          title: t("Modules"),
          worth: text(bundle.survey.message),
          columns: [t("Module"), t("Bus"), t("Protocol"), t("Address"), t("Identifier read"), t("Fault-code read")],
          rows: (bundle.survey.modules ?? []).map((module) => [
            `${text(module.ecuFamily)}${module.name ? ` — ${module.name}` : ""}`,
            text(module.logicalNetwork),
            text(module.protocol),
            text(module.requestId),
            statusWithReason(module.identifierRead),
            statusWithReason(module.dtcRead),
          ]),
        };

  const sections: ReportSection[] = [];

  const reads = bundle.module_reads ?? [];
  if (reads.length > 0) {
    sections.push({
      id: "module-reads",
      title: t("Module reads"),
      worth: worthOf(reads[0]?.routeValidation),
      columns: [t("Module"), t("Operation"), t("Answer"), t("Responder"), t("When")],
      rows: reads.map((read) => [
        text(read.ecuFamily),
        text(read.operation),
        // A read that brought nothing says why, in the answer's place.
        read.faultCodes !== undefined && read.faultCodes !== null
          ? namedCodes(read.faultCodes, t)
          : text(read.decodedResult ?? read.errorMessage ?? null),
        text(read.actualResponder),
        stamp(read.timestampUnixMs),
      ]),
    });
  }

  for (const [index, run] of (bundle.module_passports ?? []).entries()) {
    const rows = run.readings ?? [];
    if (rows.length === 0) continue;
    sections.push({
      id: `passport-${index}`,
      title: t("Module passport"),
      worth: worthOf(run.route_validation),
      columns: [
        t("Module"),
        t("Identifier"),
        t("Parameter"),
        t("Value"),
        t("JLR's catalogue"),
      ],
      rows: rows.map((row) => [
        text(row.ecuFamily),
        text(row.identifier),
        text(row.parameter),
        text(row.value),
        catalogueText(row.catalogue, t),
      ]),
      note: [
        t(
          "What each module says it is, as the text it holds. The last column is JLR's own part lineage as SDD carries it: a number that differs from it is a difference, not a fault.",
        ),
        ...((run.silent ?? []).length === 0
          ? []
          : [
              t("Kept silent, and so were not asked for the rest: {modules}.", {
                modules: (run.silent ?? []).join(", "),
              }),
            ]),
      ].join(" "),
    });
  }

  for (const [index, run] of (bundle.mileage_surveys ?? []).entries()) {
    const rows = run.readings ?? [];
    if (rows.length === 0) continue;
    sections.push({
      id: `mileage-${index}`,
      title: t("Mileage"),
      worth: worthOf(run.route_validation),
      columns: [t("Module"), t("Parameter"), t("Value")],
      // A reading shown otherwise than the catalogue scales it says so on paper too.
      rows: rows.map((row) => [
        text(row.ecuFamily),
        text(row.parameter),
        withUnit(text(row.value), row.unit) +
          (row.note === null || row.note === undefined ? "" : ` (${parameterNote(row.note)})`),
      ]),
      note: t("Every module that keeps a distance, as it keeps it. No verdict is drawn from a difference."),
    });
  }

  for (const [index, run] of (bundle.battery_reads ?? []).entries()) {
    const rows = (run.readings ?? []).filter((row) => row.value !== null && row.value !== undefined);
    if (rows.length === 0) continue;
    sections.push({
      id: `battery-${index}`,
      title: t("Battery"),
      worth: worthOf(run.route_validation),
      columns: [t("Module"), t("Parameter"), t("Value")],
      rows: rows.map((row) => [
        text(row.ecuFamily),
        batteryName(row.parameter),
        withUnit(text(row.value), row.unit),
      ]),
      note: t(
        "What the modules hold, as they hold it. This application states no threshold of its own and says nothing about whether the battery is good.",
      ),
    });
  }

  for (const [index, run] of (bundle.ccf_reads ?? []).entries()) {
    const rows = (run.readings ?? []).filter((row) => row.display !== false);
    if (rows.length === 0) continue;
    sections.push({
      id: `ccf-${index}`,
      title: t("Configuration (CCF)"),
      worth: worthOf(run.route_validation),
      columns: [t("Group"), t("Setting"), t("Value"), t("Module")],
      rows: rows.map((row) => [
        text(row.groupTitleEn),
        text(row.titleEn === "" ? row.parameter : row.titleEn),
        text(row.valueEn),
        text(row.ecuFamily),
      ]),
      note: t("The values the modules hold; the rows SDD's own editor shows."),
    });
  }

  // The service operations (ADR-0036): what was sent rather than asked,
  // each confirmed by the person, with what it erased and what came back.
  const clears = bundle.dtc_clears ?? [];
  if (clears.length > 0) {
    const answer = (clear: DtcClearRecord): string => {
      switch (clear.state) {
        case "CLEARED":
          return clear.session ? `${t("cleared")} · ${t("in session {session}", { session: clear.session })}` : t("cleared");
        case "REFUSED":
          return `${t("refused")}${clear.refusal ? `: ${refusalText(clear.refusal)}` : ""}`;
        default:
          return t("not made");
      }
    };
    sections.push({
      id: "service-operations",
      title: t("Service operations"),
      worth: worthOf(clears[0].route_validation),
      columns: [t("Time"), t("Module"), t("Operation"), t("Answer"), t("Codes before"), t("Codes after")],
      rows: clears.map((clear) => [
        stamp(clear.timestamp_unix_ms),
        text(clear.ecu_family),
        `${t("Clear the fault codes")} · SERVICE_ROUTINE`,
        answer(clear),
        String(clear.codes_before?.length ?? 0),
        clear.codes_after === null || clear.codes_after === undefined ? "—" : String(clear.codes_after.length),
      ]),
      note: t(
        "Each operation was confirmed by the person and is a service routine; the codes it erased are kept in the session bundle.",
      ),
    });
  }

  // The routine runs (ADR-0036, step 2): the self tests run, each confirmed
  // by the person, with the result as the module wrote it.
  const runs = bundle.routine_runs ?? [];
  if (runs.length > 0) {
    const ended = (run: RoutineRunRecord): string => {
      switch (run.state) {
        case "COMPLETED": {
          const verdict = {
            PASSED: t("test passed"),
            FAILED: t("test failed"),
            ABORTED: t("broken off by the module"),
          };
          return [run.verdict ? verdict[run.verdict] : t("completed"), run.result_hex || null]
            .filter((part) => part !== null)
            .join(" · ");
        }
        case "REFUSED":
          return `${t("refused")}${run.refusal ? `: ${refusalText(run.refusal)}` : ""}`;
        case "STOPPED":
          return t("stopped");
        case "TIMED_OUT":
          return t("timed out");
        default:
          return t("not made");
      }
    };
    sections.push({
      id: "routine-runs",
      title: t("Self tests run"),
      worth: worthOf(runs[0].route_validation),
      columns: [t("Time"), t("Module"), t("Test"), t("Answer"), t("Seconds"), t("Found")],
      rows: runs.map((run) => [
        stamp(run.timestamp_unix_ms),
        text(run.ecu_family),
        text(run.test_name),
        ended(run),
        String(Math.round((run.elapsed_ms ?? 0) / 1000)),
        run.codes_after === null || run.codes_after === undefined
          ? "—"
          : (run.codes_found ?? [])
              .map((dtc) => dtc.code ?? "?")
              .join(", ") || "0",
      ]),
      note: t(
        "Each run was confirmed by the person and is a service routine, run as SDD runs it; the bytes are the module's own answer. Found: the codes the module held once the run had ended and not before it.",
      ),
    });
  }

  // The modules behind a gateway (ADR-0036, amendment of 2026-12-17): read
  // through it, one at a time, after one confirmation.
  for (const [index, run] of (bundle.sub_network_reads ?? []).entries()) {
    const rows = run.modules ?? [];
    if (rows.length === 0) continue;
    type Row = (typeof rows)[number];
    const answer = (row: Row): string => {
      const gateway = text(row.gateway);
      switch (row.outcome) {
        case "ANSWERED": {
          const refused = row.negative_response;
          if (refused !== null && refused !== undefined) return `${t("refused")}: ${refusalText(refused)}`;
          const codes = (row.fault_codes ?? []).map((dtc) => `${dtc.code ?? "?"}-${dtc.failure_type ?? "?"}`);
          const said = codes.length === 0 ? t("no fault codes") : codes.join(", ");
          return row.told_apart === false
            ? `${said} · ${t(
                "Neither part number tells this module from {gateway}, so these codes may be {gateway}'s.",
                { gateway },
              )}`
            : said;
        }
        case "SILENT":
          return t("No answer");
        case "NOT_PASSED_ON":
          return row.refusal !== null && row.refusal !== undefined
            ? t("{gateway} did not pass the request on: {refusal}.", { gateway, refusal: refusalText(row.refusal) })
            : t("{gateway} did not pass the request on.", { gateway });
        case "NOT_LISTED":
          return t("{gateway} does not see it on its network: it is not fitted, or it is not working.", { gateway });
        case "GATEWAY_SILENT":
          return t("{gateway} did not answer.", { gateway });
        case "GATEWAY_ANSWERED":
          return t("{gateway} answered for itself, so nothing is known of this module.", { gateway });
        default:
          return t("not made");
      }
    };
    sections.push({
      id: `sub-network-${index}`,
      title: t("Modules read through a gateway"),
      worth: worthOf(run.route_validation),
      columns: [t("Time"), t("Module"), t("Through"), t("Part number"), t("Fault codes")],
      rows: rows.map((row) => [
        stamp(row.recorded_unix_ms),
        text(row.ecu_family),
        text(row.gateway),
        text(row.part_number),
        answer(row),
      ]),
      note: [
        t(
          "The gateway was told to pass the requests on to one module at a time, after one confirmation, and told to stop after each. Nothing was written to any module.",
        ),
        run.ended_early?.message !== undefined ? `${t(run.ended_early.message)}.` : "",
      ]
        .filter((said) => said !== "")
        .join(" "),
    });
  }

  for (const [index, run] of (bundle.live_read_runs ?? []).entries()) {
    const set = run.set ?? [];
    if (set.length === 0) continue;
    sections.push({
      id: `live-${index}`,
      title: t("Live reading"),
      worth: worthOf(run.route_validation),
      columns: [t("Module"), t("Identifier"), t("Reads")],
      rows: set.map((entry) => [
        text(entry.ecu_family),
        text(entry.identifier),
        String(entry.reads ?? 0),
      ]),
      note: t("{samples} sample(s) over {rounds} round(s); the series itself is in the bundle and the spreadsheet.", {
        samples: (run.samples ?? []).length,
        rounds: run.rounds ?? 0,
      }),
    });
  }

  const captures = (bundle.captures ?? []).length;
  const standard = (bundle.standard_obd_reads ?? []).length;
  const calibrations = (bundle.calibration_reads ?? []).length;
  if (captures + standard + calibrations > 0) {
    sections.push({
      id: "counts",
      title: t("Also recorded"),
      worth: bench ? "SYNTHETIC" : "—",
      columns: [t("What"), t("Count")],
      rows: [
        [t("Bus captures"), String(captures)],
        [t("Standard OBD-II reads"), String(standard)],
        [t("Calibration reads"), String(calibrations)],
      ],
      note: t("Each is in the bundle whole, with its own bytes and its own validation."),
    });
  }

  const report: PrintableReport = {
    bench,
    benchScenario: bundle.bench_scenario ?? null,
    applicationVersion: text(bundle.application_version),
    applicationBuild: text(bundle.application_build),
    savedAt: stamp(bundle.saved_unix_ms),
    vehicle,
    library,
    adapter,
    survey,
    sections,
    empty: sections.length === 0 && survey === null,
  };
  return mask ? maskReport(report, serial === "—" ? null : serial) : report;
}

function statusWithReason(
  summary: { status?: string; reasons?: string[] } | undefined,
): string {
  if (summary === undefined) return "—";
  const status = text(summary.status);
  const reason = (summary.reasons ?? [])[0];
  return reason === undefined ? status : `${status} — ${reason}`;
}

/**
 * Save the rendered document as one web page. Everything it needs travels
 * inside it — the styles are inlined by the caller — so the file opens and
 * prints anywhere, with no application behind it.
 */
export function saveReportHtml(html: string, stampMs: number): Promise<string | null> {
  return saveTextFile(`prowlone-report-${stampMs}.html`, html, "html");
}

/** Show a saved file in the system's file manager, so it can be attached. */
export async function revealInFolder(path: string): Promise<void> {
  if (!hasTauriRuntime()) return;
  await invoke("reveal_in_folder", { path });
}

/** The document's own styles, as text: a saved page carries them with it
 *  and prints the same anywhere (ADR-0031). The same file the application's
 *  stylesheet takes in for the report on screen. */
export const REPORT_STYLES: string = reportStyles;
