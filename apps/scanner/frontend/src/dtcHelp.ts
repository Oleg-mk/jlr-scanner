import { invoke } from "@tauri-apps/api/core";
import type { DtcHelpRequest, DtcHelpSnapshot } from "./contracts.generated";

// The core's own types, generated from its contract crate: not written here.
export type { DtcHelpRequest, DtcHelpSnapshot } from "./contracts.generated";

/**
 * SDD's help for one code (ADR-0034). A library file's help is most of the
 * file, and a check does not stop to read it: the code arrives with
 * `helpPending`, and this brings the help when a person opens it (ADR-0048,
 * amended 2026-12-16).
 */
export interface DtcHelpClient {
  load(request: DtcHelpRequest): Promise<DtcHelpSnapshot>;
}

export const defaultDtcHelpClient: DtcHelpClient = {
  load: (request) => invoke<DtcHelpSnapshot>("get_dtc_help", { request }),
};
