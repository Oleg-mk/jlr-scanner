import { invoke } from "@tauri-apps/api/core";
import { demoReadOutcome } from "./demoVehicle";
import { saveTextFile } from "./files";
import { browserDemoEnabled } from "./adapter";
import type { DiagnosticError } from "./diagnostic";
import type { VehicleDescription } from "./library";

export type ModuleReadState = "IDLE" | "SUCCEEDED" | "FAILED";
export type ModuleReadKind = "FAULT_CODES" | "IDENTIFIER";

export interface ModuleReadRequest {
  ecuFamily: string;
  kind: ModuleReadKind;
  identifier: string | null;
  context: VehicleDescription;
}

export interface DtcSummary {
  code: string;
  failureType: string;
  status: string;
  description: string | null;
  descriptionScope: string | null;
  failureTypeText: string | null;
  /** The failure type wording by SDD language code, when the data has it. */
  failureTypeTexts: Record<string, string>;
  /** Our own wording for the code in the interface's languages; English stays in `description`. */
  descriptionTexts: Record<string, string>;
  /**
   * SDD's own description in its other languages, by SDD's language code
   * (`rus`), with the same scope as `description` (ADR-0034, amended).
   */
  descriptionDataTexts: Record<string, string>;
  /**
   * What the loaded data says about this code on this car — possible causes,
   * actions required, monitoring conditions — line by line, in its own English.
   */
  help: string[];
  /**
   * The same screen in SDD's other languages, by SDD's language code — `rus`
   * from the Russian pack (ADR-0034). Each list is the same length and order
   * as `help`; a line the other pack lacks stands in English inside it.
   */
  helpTexts: Record<string, string[]>;
  /** Why there is no help, when the reason is worth saying. */
  helpNote: string | null;
}

export interface DecodedParameterSummary {
  name: string;
  /** The name in SDD's other languages, by SDD's code (`rus`), from the same catalogue in that language (ADR-0034, amended). */
  nameTexts?: Record<string, string>;
  raw: number | null;
  value: string | null;
  unit: string | null;
  state: string | null;
  /** The same state named in SDD's other languages (ADR-0034, amended). */
  stateTexts?: Record<string, string>;
  note: string | null;
}

export interface ModuleReadSnapshot {
  state: ModuleReadState;
  ecuFamily: string;
  operation: string;
  routeId: string;
  routeValidation: string;
  requestHex: string;
  responder: string | null;
  rawResponseHex: string | null;
  dataHex: string | null;
  parameters: DecodedParameterSummary[];
  dtcs: DtcSummary[];
  negativeResponse: string | null;
  pendingResponses: number;
  error: DiagnosticError | null;
  reportAvailable: boolean;
}

/**
 * The reads that bring a module's fault codes, by the shell's own names for
 * them: over CAN and over the two K-line protocols. A clear (ADR-0036) is
 * offered only after one of them, in this session, so the record keeps what
 * the clear erases.
 */
export const FAULT_CODE_OPERATIONS = [
  "Read fault codes",
  "Read confirmed fault codes",
  "Read the DS2 fault memory",
  "Read the KWP2000 fault codes",
];

/**
 * The ISO 14229-1 status byte of a code, as a word: bit 0 `testFailed` is a
 * fault present now; bit 3 `confirmedDTC` one the module holds as confirmed;
 * bit 2 `pendingDTC` one seen but not yet confirmed; none of the three, a
 * code the module still remembers — historic. Bit 7 is the warning lamp.
 * The byte itself stays beside the word.
 */
export function dtcStatusWords(status: string): { word: string; lamp: boolean } {
  const bits = Number.parseInt(status, 16);
  if (Number.isNaN(bits)) return { word: "Status unknown", lamp: false };
  const lamp = (bits & 0x80) !== 0;
  if ((bits & 0x01) !== 0) return { word: "Present now", lamp };
  if ((bits & 0x08) !== 0) return { word: "Confirmed", lamp };
  if ((bits & 0x04) !== 0) return { word: "Pending", lamp };
  return { word: "Historic", lamp };
}

export function isFaultCodesRead(snapshot: ModuleReadSnapshot): boolean {
  return snapshot.state === "SUCCEEDED" && FAULT_CODE_OPERATIONS.includes(snapshot.operation);
}

export interface ModuleReadClient {
  getState(): Promise<ModuleReadSnapshot>;
  read(request: ModuleReadRequest): Promise<ModuleReadSnapshot>;
  getReportJson(): Promise<string>;
}

export const createModuleReadSnapshot = (): ModuleReadSnapshot => ({
  state: "IDLE",
  ecuFamily: "",
  operation: "",
  routeId: "",
  routeValidation: "",
  requestHex: "",
  responder: null,
  rawResponseHex: null,
  dataHex: null,
  parameters: [],
  dtcs: [],
  negativeResponse: null,
  pendingResponses: 0,
  error: null,
  reportAvailable: false,
});

class TauriModuleReadClient implements ModuleReadClient {
  getState() {
    return invoke<ModuleReadSnapshot>("get_module_read_state");
  }

  read(request: ModuleReadRequest) {
    return invoke<ModuleReadSnapshot>("read_module", { request });
  }

  getReportJson() {
    return invoke<string>("get_module_read_report_json");
  }
}

class BrowserModuleReadClient implements ModuleReadClient {
  private last: ModuleReadSnapshot = createModuleReadSnapshot();

  getState() {
    return Promise.resolve(this.last);
  }

  read(request: ModuleReadRequest): Promise<ModuleReadSnapshot> {
    if (!browserDemoEnabled()) {
      this.last = {
        ...createModuleReadSnapshot(),
        state: "FAILED",
        ecuFamily: request.ecuFamily,
        error: {
          category: "ADAPTER_NOT_FOUND",
          message: "Reading a module needs the desktop application and a connected adapter.",
          technicalDetails: null,
          stage: "ADAPTER_VALIDATION",
        },
      };
      return Promise.resolve(this.last);
    }
    this.last = demoReadOutcome(request, createModuleReadSnapshot());
    return Promise.resolve(this.last);
  }

  getReportJson() {
    return Promise.resolve(
      JSON.stringify({
        sessionId: "f10-browser-demo",
        executionSource: "SIMULATOR",
        note: "Development browser demo — no adapter or vehicle interaction",
      }),
    );
  }
}

function hasTauriRuntime() {
  return (
    typeof window !== "undefined" &&
    "__TAURI_INTERNALS__" in (window as Window & { __TAURI_INTERNALS__?: unknown })
  );
}

export const defaultModuleReadClient: ModuleReadClient = hasTauriRuntime()
  ? new TauriModuleReadClient()
  : new BrowserModuleReadClient();

/** Save the module read report where the user chooses; resolves to the path, or null when cancelled. */
export function saveModuleReadReportFile(json: string) {
  const parsed = JSON.parse(json) as { sessionId?: string };
  const session = parsed.sessionId ?? "module-read";
  return saveTextFile(`prowlone-${session}.json`, json);
}
