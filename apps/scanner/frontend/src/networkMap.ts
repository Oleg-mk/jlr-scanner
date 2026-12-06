import { currentLanguage, t } from "./i18n";
import type { CcfReading, ConfigurationPresence } from "./contracts.generated";
import type { GatewaySummary, ModuleSurveyEntry } from "./library";
import type { ModuleReadSnapshot } from "./moduleRead";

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
}

export function moduleReasons(module: ModuleSurveyEntry): string[] {
  const reasons = Array.from(new Set([...module.identifierRead.reasons, ...module.dtcRead.reasons]));
  if (moduleRoute(module) === "none") {
    const note = gatewayNote(module.gateway ?? null, module.logicalNetwork);
    if (note !== null) reasons.push(note);
  }
  return reasons;
}

export function nodeStatus(
  module: ModuleSurveyEntry,
  outcome: ModuleReadSnapshot | undefined,
  reading: boolean,
  configuration?: ConfigurationWord,
): NodeStatus {
  const verdict = configuration?.presence.verdict;
  if (reading) {
    return { state: "reading", label: t("Reading…"), detail: t("A read-only request is in flight.") };
  }
  if (outcome !== undefined && outcome.state === "SUCCEEDED") {
    if (outcome.negativeResponse !== null) {
      return {
        state: "declined",
        label: t("Declined"),
        detail: t("The module answered with a negative response: {response}.", {
          response: outcome.negativeResponse,
        }),
      };
    }
    const faults = outcome.dtcs.length;
    const who = outcome.responder ?? t("the module");
    const answered =
      faults > 0
        ? t("Answered from {who} with {count} fault code(s).", { who, count: faults })
        : t("Answered from {who}; no fault codes.", { who });
    return {
      state: "answered",
      label:
        faults === 0 ? t("Answered") : faults === 1 ? t("1 fault code") : t("{count} fault codes", { count: faults }),
      // A module that answers where the configuration says it is not fitted
      // is a finding: the configuration was not updated after a retrofit.
      detail:
        verdict === "NOT_FITTED" && configuration !== undefined
          ? `${answered} ${t(
              "The car's configuration says it is not fitted ({because}): the configuration may not match the car.",
              { because: configuration.because },
            )}`
          : answered,
    };
  }
  if (outcome !== undefined && outcome.state === "FAILED") {
    if (outcome.error?.category === "NO_RESPONSE_FROM_ECU") {
      if (module.wake !== undefined && module.wake !== null) {
        return {
          state: "needs_wakeup",
          label: t("Not woken"),
          detail: t(
            "No answer. SDD connects this module through {module} ({method}) before reading it; this read-only stage sends no such command, so its silence is expected.",
            { module: module.wake.module, method: module.wake.method },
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
            label: t("Not reachable"),
            detail: reasons[0] ?? t("The data does not place this module on an adapter route."),
          };
    }
  }
}

export function routeText(module: ModuleSurveyEntry): string {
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
 * behind a gateway module that SDD opens with a routine command. A
 * read-only stage sends no commands, so they wait for stage 2.
 */
export function isGatewayedSubNetwork(bus: string | null) {
  return bus !== null && (/^SUB_/.test(bus) || bus === "NGI");
}

/**
 * Why a module behind a gateway waits, from what the data says about the
 * gateway (ADR-0039): the routine SDD would send and this stage does not,
 * a 29-bit layout the data does not compose, NGI not read yet. A library
 * issued before the gateway was recorded falls back to the bus's name.
 */
export function gatewayNote(gateway: GatewaySummary | null, bus: string | null): string | null {
  if (gateway === null) {
    return isGatewayedSubNetwork(bus)
      ? t(
          "Behind a gateway: SDD opens it with a routine command, which this read-only stage does not send. Planned for stage 2; the address is known.",
        )
      : null;
  }
  const module = gateway.module;
  switch (gateway.accessMethod) {
    case "ROUTINE_CONTROL":
      return t(
        "Behind the gateway {module}: SDD opens it with a routine command, which this read-only stage does not send. Planned for stage 2; the address is known.",
        { module },
      );
    case "NETWORK_ADDRESSED":
      return gateway.layout !== null
        ? t(
            "Behind the gateway {module}: SDD addresses this sub-network with a 29-bit layout whose composition is not in the data. It waits for a capture or a document that names it.",
            { module },
          )
        : t(
            "Behind the gateway {module}, by each module's own address; no adapter route is recorded for this car.",
            { module },
          );
    case "NGI_NETWORK_ADDRESSED":
      return t("Behind the gateway {module} on NGI, which this product has not read about yet.", { module });
    default:
      return t("Behind the gateway {module} ({method}).", { module, method: gateway.accessMethod });
  }
}

/**
 * The note under a lane of a gatewayed sub-network: for one reached through
 * its gateway by address, that the route is this product's reading of the
 * data (ADR-0039); for one not reached, why it waits.
 */
function laneNote(kind: LaneKind, bus: string, modules: ModuleSurveyEntry[]): string | null {
  const gateway = modules.find((module) => module.gateway)?.gateway ?? null;
  if (kind === "hypothesis") {
    return gateway !== null && gateway.accessMethod === "NETWORK_ADDRESSED"
      ? t(
          "SDD reaches this sub-network through {module} by each module's own address, with no command. That the gateway forwards a read unasked is this product's reading of the data, unverified until a module here answers.",
          { module: gateway.module },
        )
      : null;
  }
  if (kind !== "unbound") return null;
  if (gateway === null) {
    return isGatewayedSubNetwork(bus)
      ? t(
          "SDD reaches this sub-network through a gateway module with a routine command. This stage only reads and sends no commands, so these modules wait for stage 2; their addresses are known and nothing else is missing.",
        )
      : null;
  }
  const module = gateway.module;
  switch (gateway.accessMethod) {
    case "ROUTINE_CONTROL":
      return t(
        "SDD reaches this sub-network through {module} with a routine command. This stage only reads and sends no commands, so these modules wait for stage 2; their addresses are known and nothing else is missing.",
        { module },
      );
    case "NETWORK_ADDRESSED":
      return gateway.layout !== null
        ? t(
            "SDD reaches this sub-network through {module} by network address on a 29-bit layout whose composition is not in the data; these modules wait for a capture or a document that names it.",
            { module },
          )
        : gatewayNote(gateway, bus);
    case "NGI_NETWORK_ADDRESSED":
      return t(
        "SDD reaches this sub-network through {module} on NGI, which this product has not read about yet; these modules wait.",
        { module },
      );
    default:
      return gatewayNote(gateway, bus);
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
      const reason = sorted.map(moduleReasons).find((reasons) => reasons.length > 0)?.[0];
      route = reason !== undefined ? t("not bound: {reason}", { reason }) : t("not bound to the adapter");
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
