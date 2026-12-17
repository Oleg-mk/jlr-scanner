import { invoke } from "@tauri-apps/api/core";
import { browserDemoEnabled } from "./adapter";
import type {
  ModuleReadSnapshot,
  SubNetworkModuleRead,
  SubNetworkReadSnapshot,
} from "./contracts.generated";
import { t } from "./i18n";
import type { ModuleSurveyEntry, VehicleDescription } from "./library";
import { createModuleReadSnapshot } from "./moduleRead";

/**
 * The modules behind a gateway (ADR-0036, amendment of 2026-12-17): the
 * multimedia ring of most cars, which no check reaches because its gateway
 * passes requests on only when it is told to. The core owns the run - one
 * module at a time, the gateway told to pass its requests on and told to stop
 * around each - and the interface looks at it as it goes.
 */

// The core's own types, generated from its contract crate: not written here.
export type {
  SubNetworkModuleRead,
  SubNetworkOutcome,
  SubNetworkReadSnapshot,
  SubNetworkReadState,
} from "./contracts.generated";

export interface SubNetworkClient {
  getState(): Promise<SubNetworkReadSnapshot>;
  start(subNetwork: string, context: VehicleDescription): Promise<SubNetworkReadSnapshot>;
  finish(): Promise<SubNetworkReadSnapshot>;
}

/**
 * Said beside the codes of a module whose part number does not tell it from
 * its gateway: what answers from behind a gateway answers with the gateway's
 * own identifiers.
 */
export function mayBeTheGateways(row: SubNetworkModuleRead): string {
  return t("Neither part number tells this module from {gateway}, so these codes may be {gateway}'s.", {
    gateway: row.gateway,
  });
}

/** The way through a gateway that this operation knows, as the data writes it. */
const OPENED_BY_ROUTINE = "ROUTINE_CONTROL";

/** A module the data puts behind such a gateway, with an address there. */
export function readThroughGateway(module: ModuleSurveyEntry): boolean {
  const gateway = module.gateway ?? null;
  return (
    gateway !== null &&
    gateway.accessMethod === OPENED_BY_ROUTINE &&
    (gateway.gatewayFamily ?? null) !== null &&
    (gateway.nodeAddress ?? null) !== null
  );
}

export const createSubNetworkSnapshot = (): SubNetworkReadSnapshot => ({
  state: "IDLE",
  subNetwork: "",
  operation: "SUB_NETWORK_READ",
  safetyClass: "SERVICE_ROUTINE",
  routeValidation: "",
  planned: 0,
  asked: 0,
  answered: 0,
  current: null,
  modules: [],
  error: null,
  reportAvailable: false,
});

class TauriSubNetworkClient implements SubNetworkClient {
  /** The core moves the run by itself: asking here sends nothing to the car. */
  getState() {
    return invoke<SubNetworkReadSnapshot>("get_sub_network_state");
  }

  start(subNetwork: string, context: VehicleDescription) {
    return invoke<SubNetworkReadSnapshot>("start_sub_network_read", { request: { subNetwork, context } });
  }

  finish() {
    return invoke<SubNetworkReadSnapshot>("finish_sub_network_read");
  }
}

function demoRead(ecuFamily: string, nodeAddress: string): ModuleReadSnapshot {
  return {
    ...createModuleReadSnapshot(),
    state: "SUCCEEDED",
    ecuFamily,
    operation: "Read fault codes",
    routeId: "ms-can",
    routeValidation: "BROWSER_PREVIEW",
    requestHex: "19 02 AF",
    responder: nodeAddress,
    rawResponseHex: "59 02 FF",
  };
}

/** The browser preview: one module answers, with nothing behind it. */
class BrowserSubNetworkClient implements SubNetworkClient {
  private last = createSubNetworkSnapshot();

  getState() {
    if (this.last.state === "RUNNING") {
      const row: SubNetworkModuleRead = {
        ecuFamily: "AAM",
        gateway: "ICM",
        nodeAddress: "0x86",
        outcome: "ANSWERED",
        refusal: null,
        partNumber: "PREVIEW-18T806-AA",
        gatewayPartNumber: "PREVIEW-10E889-AA",
        toldApart: true,
        read: demoRead("AAM", "0x86"),
      };
      this.last = { ...this.last, state: "FINISHED", asked: 1, answered: 1, current: null, modules: [row] };
    }
    return Promise.resolve(this.last);
  }

  start(subNetwork: string) {
    this.last = {
      ...createSubNetworkSnapshot(),
      state: "RUNNING",
      subNetwork,
      routeValidation: "BROWSER_PREVIEW",
      planned: 1,
      current: "AAM",
    };
    return Promise.resolve(this.last);
  }

  finish() {
    return this.getState();
  }
}

export const defaultSubNetworkClient: SubNetworkClient = browserDemoEnabled()
  ? new BrowserSubNetworkClient()
  : new TauriSubNetworkClient();
