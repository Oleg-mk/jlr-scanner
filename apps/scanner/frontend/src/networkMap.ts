import { currentLanguage, t } from "./i18n";
import type { CcfReading, ConfigurationPresence } from "./contracts.generated";
import type { GatewaySummary, ModuleSurveyEntry } from "./library";
import { FAULT_CODE_OPERATIONS, type ModuleReadSnapshot } from "./moduleRead";
import { mayBeTheGateways, readThroughGateway, type SubNetworkModuleRead } from "./subNetworkRead";
import { refusalText } from "./refusals";

/**
 * The vehicle network as SDD draws it — buses as lanes, modules as nodes —
 * but with every state explained. Pure functions over the survey and the
 * reads made so far; nothing here talks to the adapter.
 */

export type RouteKind = "documented" | "hypothesis" | "none";

/** How the survey placed a module relative to the adapter. */
export function moduleRoute(module: ModuleSurveyEntry): RouteKind {
  const statuses = [module.identifierRead.status, module.dtcRead.status];
  if (statuses.includes("REACHABLE")) return "documented";
  if (statuses.includes("HYPOTHESIS")) return "hypothesis";
  return "none";
}

export type NodeState =
  | "reachable"
  | "hypothesis"
  | "unreachable"
  | "not_applicable"
  | "reading"
  | "answered"
  | "declined"
  | "silent"
  | "optional_silent"
  | "not_fitted"
  | "fitted_silent"
  | "needs_wakeup"
  | "failed";

/**
 * The platform document marks a module `optional` when the car may be built
 * without it. SDD draws such a module, silent, as not fitted — neutral, not
 * a fault — and only a silent `mandatory` one in red. `dealer` and an
 * unstated fitment stay faults: what SDD draws for them is not known.
 */
export function isOptional(module: ModuleSurveyEntry): boolean {
  return module.fitment === "optional";
}

/**
 * SDD connects this module through another before reading it (the VIM
 * through the BCM); this read-only stage sends no such command, so the
 * module's silence is expected - it is fitted, not reached.
 */
export function needsWakeup(module: ModuleSurveyEntry): boolean {
  return module.wake !== undefined && module.wake !== null;
}

/**
 * What the car's own configuration says of one optional module (ADR-0046):
 * SDD's verdict for it, and the configuration rows that decided, in the
 * reader's language — "TV screen: Without TV".
 */
export interface ConfigurationWord {
  presence: ConfigurationPresence;
  because: string;
}

/** SDD's text in the interface's language where SDD has it (Russian or English). */
function sddWords(english: string, russian: string, fallback: string): string {
  if (currentLanguage() === "ru" && russian !== "") return russian;
  if (english !== "") return english;
  if (russian !== "") return russian;
  return fallback;
}

/**
 * The configuration's word on a module, from the read's verdicts and its
 * readings; none where the configuration was not read or does not decide.
 */
export function configurationWord(
  ecuFamily: string,
  presence: ConfigurationPresence[] | undefined,
  readings: CcfReading[],
): ConfigurationWord | undefined {
  const found = presence?.find((entry) => entry.ecuFamily === ecuFamily);
  if (found === undefined || found.verdict === "UNDETERMINED") return undefined;
  const rows = new Map<string, string>();
  for (const cause of found.causes) {
    if (rows.has(cause.parameter)) continue;
    const row = readings.find((reading) => reading.parameter === cause.parameter);
    const title =
      row === undefined
        ? cause.parameter
        : sddWords(row.titleEn, row.titleRu, sddWords(row.groupTitleEn, row.groupTitleRu, row.parameter));
    const value = row === undefined ? cause.option : sddWords(row.valueEn ?? "", row.valueRu ?? "", cause.option);
    rows.set(cause.parameter, `${title}: ${value}`);
  }
  return { presence: found, because: Array.from(rows.values()).join("; ") };
}

export interface NodeStatus {
  state: NodeState;
  /** Two or three words, shown beside the node and read out with it. */
  label: string;
  /** The reason or the answer, in a sentence. */
  detail: string;
  /** It answered, and holds fault codes: the tile a person is looking for. */
  codes?: boolean;
}

export function moduleReasons(module: ModuleSurveyEntry): string[] {
  const reasons = Array.from(new Set([...module.identifierRead.reasons, ...module.dtcRead.reasons]));
  if (moduleRoute(module) === "none") {
    const through = readThroughGateway(module);
    const note = gatewayNote(module.gateway ?? null, module.logicalNetwork, through);
    // What a route of its own would need is no news of a module that is read
    // through its gateway.
    if (through && note !== null) return [note];
    if (note !== null) reasons.push(note);
  }
  return reasons;
}

/**
 * How many modules have no route of their own and are read through their
 * gateway: counted apart from those nothing reaches, everywhere the counts
 * of a survey are shown.
 */
export function countBehindGateway(modules: ModuleSurveyEntry[]): number {
  return modules.filter((module) => moduleRoute(module) === "none" && readThroughGateway(module)).length;
}

/** The gateway a module is read through, as the survey lists it. */
function gatewayOf(module: ModuleSurveyEntry): string {
  return module.gateway?.gatewayFamily ?? "";
}

/**
 * A module its gateway does not name on its network. It was not asked, for
 * the gateway passes nothing on to it; whether that is as it should be is for
 * the car's configuration to say, or for the data (ADR-0036, amended
 * 2026-12-20).
 */
export function notListed(
  module: ModuleSurveyEntry,
  gateway: string,
  configuration?: ConfigurationWord,
): NodeStatus {
  const verdict = configuration?.presence.verdict;
  if (verdict === "NOT_FITTED") {
    return {
      state: "not_fitted",
      label: t("Not fitted"),
      detail: t(
        "{gateway} does not see it on its network, and the car's configuration says it is not fitted.",
        { gateway },
      ),
    };
  }
  const label = t("Not seen by {gateway}", { gateway });
  if (verdict === "FITTED") {
    return {
      state: "fitted_silent",
      label,
      detail: t(
        "{gateway} does not see it on its network, though the car's configuration says it is fitted: it may be without power or not working.",
        { gateway },
      ),
    };
  }
  return isOptional(module)
    ? {
        state: "optional_silent",
        label,
        detail: t("{gateway} does not see it on its network: it is not fitted, or it is not working.", {
          gateway,
        }),
      }
    : {
        state: "fitted_silent",
        label,
        detail: t(
          "{gateway} does not see it on its network, though every such car has it: it may be without power or not working.",
          { gateway },
        ),
      };
}

export function nodeStatus(
  module: ModuleSurveyEntry,
  outcome: ModuleReadSnapshot | undefined,
  reading: boolean,
  configuration?: ConfigurationWord,
  throughGateway?: SubNetworkModuleRead,
): NodeStatus {
  const verdict = configuration?.presence.verdict;
  if (reading) {
    return { state: "reading", label: t("Reading…"), detail: t("A read-only request is in flight.") };
  }
  if (throughGateway?.outcome === "NOT_LISTED") {
    return notListed(module, throughGateway.gateway, configuration);
  }
  if (outcome !== undefined && outcome.state === "SUCCEEDED") {
    if (outcome.negativeResponse !== null) {
      return {
        state: "declined",
        label: t("Declined"),
        detail: t("The module answered with a negative response: {response}.", {
          response: refusalText(outcome.negativeResponse),
        }),
      };
    }
    const faults = outcome.dtcs.length;
    const who = outcome.responder ?? t("the module");
    // An answer to another request than the codes says nothing of them (2026-12-22).
    const ofCodes = FAULT_CODE_OPERATIONS.includes(outcome.operation);
    const answered = !ofCodes
      ? t("Answered from {who}.", { who })
      : faults > 0
        ? t("Answered from {who} with {count} fault code(s).", { who, count: faults })
        : t("Answered from {who}; no fault codes.", { who });
    let detail = answered;
    if (throughGateway !== undefined && !throughGateway.toldApart) {
      detail = `${answered} ${mayBeTheGateways(throughGateway)}`;
    } else if (verdict === "NOT_FITTED" && configuration !== undefined) {
      // A module that answers where the configuration says it is not fitted
      // is a finding: the configuration was not updated after a retrofit.
      detail = `${answered} ${t(
        "The car's configuration says it is not fitted ({because}): the configuration may not match the car.",
        { because: configuration.because },
      )}`;
    }
    return {
      state: "answered",
      label:
        faults === 0 ? t("Answered") : faults === 1 ? t("1 fault code") : t("{count} fault codes", { count: faults }),
      detail,
      codes: faults > 0,
    };
  }
  if (outcome !== undefined && outcome.state === "FAILED") {
    if (outcome.error?.category === "NO_RESPONSE_FROM_ECU") {
      if (module.wake !== undefined && module.wake !== null) {
        return {
          state: "needs_wakeup",
          label: t("Not woken"),
          detail: t(
            "No answer, as expected: SDD wakes this module through {module}, whose security it opens first. ProwlOne opens no module's security.",
            { module: module.wake.module },
          ),
        };
      }
      if (isOptional(module) && verdict === "NOT_FITTED" && configuration !== undefined) {
        return {
          state: "not_fitted",
          label: t("Not fitted"),
          detail: t("No answer, as the car's configuration says: {because}.", {
            because: configuration.because,
          }),
        };
      }
      if (isOptional(module) && verdict === "FITTED" && configuration !== undefined) {
        return {
          state: "fitted_silent",
          label: t("Fitted, no answer"),
          detail: t("No answer, though the car's configuration says this module is fitted: {because}.", {
            because: configuration.because,
          }),
        };
      }
      if (isOptional(module)) {
        return {
          state: "optional_silent",
          label: t("Optional, not fitted?"),
          detail: t(
            "No answer. SDD lists this module as optional on this car, and shows it silent as not fitted rather than as a fault.",
          ),
        };
      }
      return {
        state: "silent",
        label: t("No answer"),
        detail:
          moduleRoute(module) === "hypothesis"
            ? t("No answer on the hypothesised route. Silence does not confirm it; the report records the attempt.")
            : t("No answer within the timeout. The module may be absent, asleep, or on another bus."),
      };
    }
    return {
      state: "failed",
      label: t("Failed"),
      detail: outcome.error?.message ?? t("The read failed before an answer."),
    };
  }
  switch (moduleRoute(module)) {
    case "documented":
      return {
        state: "reachable",
        label: t("Reachable"),
        detail: t("Documented route: {route}.", { route: routeText(module) }),
      };
    case "hypothesis":
      return {
        state: "hypothesis",
        label: t("Unverified route"),
        detail: t("Route is a hypothesis: {route}. A read-only answer confirms it; silence refutes it.", {
          route: routeText(module),
        }),
      };
    default: {
      // Left out for want of a detail of the car, not because the car is
      // another: the notice above the check asks for it.
      if (module.applicability === "INSUFFICIENT_CONTEXT") {
        return {
          state: "not_applicable",
          label: t("Car not fully described"),
          detail: t(
            "This module's data depends on something not yet chosen in the car's description: the model years, the engine or its variant.",
          ),
        };
      }
      const reasons = moduleReasons(module);
      const notApplicable =
        module.identifierRead.status === "NOT_APPLICABLE" &&
        module.dtcRead.status === "NOT_APPLICABLE";
      return notApplicable
        ? {
            state: "not_applicable",
            label: t("Not on this vehicle"),
            detail: reasons[0] ?? t("The data does not associate this module with the described vehicle."),
          }
        : {
            state: "unreachable",
            label: readThroughGateway(module)
              ? t("Behind {gateway}", { gateway: gatewayOf(module) })
              : t("Not reachable"),
            detail: reasons[0] ?? t("The data does not place this module on an adapter route."),
          };
    }
  }
}

export function routeText(module: ModuleSurveyEntry): string {
  if (readThroughGateway(module)) {
    return t("through {gateway}, at {address}", {
      gateway: gatewayOf(module),
      address: module.gateway?.nodeAddress ?? "",
    });
  }
  if (module.backendRoute === null) return t("no adapter route");
  const parts = [module.backendRoute];
  if (module.pins !== null) parts.push(t("pins {pins}", { pins: module.pins }));
  if (module.bitrateBps !== null) parts.push(`${module.bitrateBps / 1000} kbit/s`);
  return parts.join(" · ");
}

export type LaneKind = "documented" | "hypothesis" | "unbound" | "unplaced";

export interface Lane {
  id: string;
  name: string;
  kind: LaneKind;
  /** The adapter route text, or why there is none. */
  route: string;
  /** For a gatewayed sub-network: why it waits, in words a tester can trust. */
  note: string | null;
  modules: ModuleSurveyEntry[];
}

/**
 * SDD's sub-networks — the MOST ring, a second CAN, the newer NGI — sit
 * behind a gateway module. Most pass a request on only after a routine
 * command, and those are read by an operation of the service mode (ADR-0036,
 * amendment of 2026-12-17).
 */
export function isGatewayedSubNetwork(bus: string | null) {
  return bus !== null && (/^SUB_/.test(bus) || bus === "NGI");
}

/**
 * Why no check reaches a module behind a gateway, from what the data says
 * about the gateway (ADR-0039): it is opened by a routine command, and so by
 * a button of its own; or a 29-bit layout the data does not compose. A
 * library issued before the gateway was recorded falls back to the bus's
 * name.
 *
 * @param addressed Whether the data gives the module an address behind it.
 */
export function gatewayNote(
  gateway: GatewaySummary | null,
  bus: string | null,
  addressed: boolean,
): string | null {
  if (gateway === null) {
    return isGatewayedSubNetwork(bus)
      ? t("Behind a gateway that the loaded library does not name; a library issued now names it.")
      : null;
  }
  const module = gateway.module;
  switch (gateway.accessMethod) {
    case "ROUTINE_CONTROL":
      return addressed
        ? t(
            "Behind the gateway {module}: it passes a request on only after a command. Read in the service mode, by the button of this lane.",
            { module },
          )
        : t(
            "Behind the gateway {module}: it passes a request on only after a command, and the loaded data gives this module no address there.",
            { module },
          );
    case "NETWORK_ADDRESSED":
    case "NGI_NETWORK_ADDRESSED":
      return gateway.layout !== null
        ? t(
            "Behind the gateway {module}: SDD addresses this sub-network with a 29-bit layout whose composition is not in the data. It waits for a capture or a document that names it.",
            { module },
          )
        : t(
            "Behind the gateway {module}, by each module's own address; no adapter route is recorded for this car.",
            { module },
          );
    default:
      return t("Behind the gateway {module} ({method}).", { module, method: gateway.accessMethod });
  }
}

/**
 * The note under a lane of a sub-network no check reaches: why it waits. One
 * reached through its gateway by each module's own address is a lane like any
 * other, and needs no note.
 */
function laneNote(kind: LaneKind, bus: string, modules: ModuleSurveyEntry[]): string | null {
  const gateway = modules.find((module) => module.gateway)?.gateway ?? null;
  if (kind !== "unbound") return null;
  if (gateway === null) return gatewayNote(gateway, bus, false);
  const module = gateway.module;
  switch (gateway.accessMethod) {
    case "ROUTINE_CONTROL":
      return t(
        "These modules sit behind {module}, which passes a request on only after a command. They are read apart from the check, in the service mode.",
        { module },
      );
    case "NETWORK_ADDRESSED":
      return gateway.layout !== null
        ? t(
            "SDD reaches this sub-network through {module} by network address on a 29-bit layout whose composition is not in the data; these modules wait for a capture or a document that names it.",
            { module },
          )
        : gatewayNote(gateway, bus, false);
    default:
      return gatewayNote(gateway, bus, false);
  }
}

const laneOrder: Record<LaneKind, number> = {
  documented: 0,
  hypothesis: 1,
  unbound: 2,
  unplaced: 3,
};

/** Group the survey by logical bus, most useful lanes first. */
export function lanes(modules: ModuleSurveyEntry[]): Lane[] {
  const byBus = new Map<string, ModuleSurveyEntry[]>();
  for (const module of modules) {
    const key = module.logicalNetwork ?? "";
    byBus.set(key, [...(byBus.get(key) ?? []), module]);
  }
  const result: Lane[] = [];
  for (const [bus, members] of byBus) {
    const sorted = [...members].sort((left, right) => left.ecuFamily.localeCompare(right.ecuFamily));
    const documented = sorted.find((module) => moduleRoute(module) === "documented");
    const hypothesis = sorted.find((module) => moduleRoute(module) === "hypothesis");
    let kind: LaneKind;
    let route: string;
    if (bus === "") {
      kind = "unplaced";
      route = t("bus not recorded in the data");
    } else if (documented !== undefined) {
      kind = "documented";
      route = routeText(documented);
    } else if (hypothesis !== undefined) {
      kind = "hypothesis";
      route = t("unverified: {route}", { route: routeText(hypothesis) });
    } else {
      kind = "unbound";
      const through = sorted.find(readThroughGateway);
      const reason = sorted.map(moduleReasons).find((reasons) => reasons.length > 0)?.[0];
      route =
        through !== undefined
          ? t("behind {gateway}", { gateway: gatewayOf(through) })
          : reason !== undefined
            ? t("not bound: {reason}", { reason })
            : t("not bound to the adapter");
    }
    result.push({
      id: bus === "" ? "unplaced" : bus,
      name: bus === "" ? t("No bus") : bus,
      kind,
      route,
      note: laneNote(kind, bus, sorted),
      modules: sorted,
    });
  }
  return result.sort(
    (left, right) => laneOrder[left.kind] - laneOrder[right.kind] || left.name.localeCompare(right.name),
  );
}

/** Modules a read-only check may be attempted on. */
export function checkableModules(
  modules: ModuleSurveyEntry[],
  includeHypothesis: boolean,
): ModuleSurveyEntry[] {
  return modules.filter((module) => {
    const route = moduleRoute(module);
    return route === "documented" || (includeHypothesis && route === "hypothesis");
  });
}
