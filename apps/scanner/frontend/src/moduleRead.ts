import { invoke } from "@tauri-apps/api/core";
import { demoReadOutcome } from "./demoVehicle";
import { saveTextFile } from "./files";
import { browserDemoEnabled } from "./adapter";
import type { DtcSummary, ModuleReadRequest, ModuleReadSnapshot } from "./contracts.generated";

// The core's own types, generated from its contract crate: not written here.
export type {
  DecodedParameterSummary,
  DtcSummary,
  ModuleReadKind,
  ModuleReadRequest,
  ModuleReadSnapshot,
  ModuleReadState,
} from "./contracts.generated";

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

/**
 * How a fault stands, in words: by the ISO 14229 status byte, or in the
 * module's own way where its protocol has no such byte (ADR-0029, amended
 * 2026-12-19) - and "unknown" where the module says neither.
 */
export function dtcStateWords(dtc: Pick<DtcSummary, "status" | "present">): { word: string; lamp: boolean } {
  if (dtc.present === true) return { word: "Present now", lamp: false };
  if (dtc.present === false) return { word: "Historic", lamp: false };
  return dtcStatusWords(dtc.status);
}

/** A read that brought the codes: a refusal brought none, and opens no clear (ADR-0036, amended 2026-12-22). */
export function isFaultCodesRead(snapshot: ModuleReadSnapshot): boolean {
  return (
    snapshot.state === "SUCCEEDED" &&
    snapshot.negativeResponse === null &&
    FAULT_CODE_OPERATIONS.includes(snapshot.operation)
  );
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
  link: 0,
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
