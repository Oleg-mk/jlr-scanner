import { dataText, t, useLanguage } from "../i18n";
import type { CcfReading, ConfigurationPresence } from "../contracts.generated";
import type { ModuleSurveyEntry, VehicleDescription, VehicleSurveySnapshot } from "../library";
import type { MissingDetail } from "../missingDetail";
import type { ModuleReadSnapshot } from "../moduleRead";
import { configurationWord, countBehindGateway, lanes, nodeStatus, type NodeState } from "../networkMap";
import { silentBusText, type SilentBusNotice } from "../silentBus";
import {
  readThroughGateway,
  type SubNetworkModuleRead,
  type SubNetworkReadSnapshot,
} from "../subNetworkRead";
import { KeyRow } from "./KeyRow";
import { GatewayReading } from "./GatewayReading";

/**
 * The one line under the map, in the reader's own language.
 *
 * The shell built this sentence in English and the interface printed it as
 * it came, so a Ukrainian or Russian screen carried one English line in the
 * middle of it (the owner, 2026-09-18). The counts are the shell's; the
 * sentence is the interface's.
 */
function surveyCount(survey: VehicleSurveySnapshot): string {
  // Nothing found is its own sentence, and it says what to check.
  if (survey.modules.length === 0) {
    return t(
      "No modules are known for this vehicle in the loaded data. Check the programme name and the SDD breakpoint marker, and that a library is loaded.",
    );
  }
  // Those read from their own lane, through a gateway, are told apart from
  // those nothing reaches.
  const behind = countBehindGateway(survey.modules);
  const counted = {
    known: survey.modules.length,
    reachable: survey.reachable,
    hypothesis: survey.hypothesis,
    behind,
    unreachable: survey.unreachable - behind,
  };
  // A route nobody has settled is counted only where there is one: since
  // SDD's own way settled them (2026-12-19) a library has none of itself.
  if (survey.hypothesis === 0) {
    return behind > 0
      ? t(
          "{known} modules known: {reachable} reachable over the adapter, {behind} behind a gateway, {unreachable} not reachable.",
          counted,
        )
      : t("{known} modules known: {reachable} reachable over the adapter, {unreachable} not reachable.", counted);
  }
  return behind > 0
    ? t(
        "{known} modules known: {reachable} reachable over the adapter, {hypothesis} on an unverified route, {behind} behind a gateway, {unreachable} not reachable.",
        counted,
      )
    : t(
        "{known} modules known: {reachable} reachable over the adapter, {hypothesis} on an unverified route, {unreachable} not reachable.",
        counted,
      );
}

/**
 * The detail of the car nobody chose, said before the check it would cut
 * short, and chosen on the spot.
 */
function DetailNotice({
  missing,
  disabled,
  onDescribe,
}: {
  missing: MissingDetail;
  disabled: boolean;
  onDescribe: (vehicle: VehicleDescription) => void;
}) {
  const modules = missing.leavesOut.map((module) => module.ecuFamily);
  const named = modules.slice(0, NAMED_MODULES).join(", ");
  const more = modules.length - NAMED_MODULES;
  const list = more > 0 ? t("{named} and {more} more", { named, more }) : named;
  const words = {
    years: {
      label: t("Model years"),
      said: t("The model years are not chosen. The check would leave out: {modules}.", { modules: list }),
    },
    engine: {
      label: t("Engine"),
      said: t("The engine is not chosen. The check would leave out: {modules}.", { modules: list }),
    },
    variant: {
      label: t("Engine variant"),
      said: t("The engine variant is not chosen. The check would leave out: {modules}.", { modules: list }),
    },
  }[missing.detail];
  return (
    <div className="detail-notice" role="status">
      <p>{words.said}</p>
      <label className="field">
        <span>{words.label}</span>
        <select
          value=""
          disabled={disabled}
          onChange={(event) => onDescribe(missing.choose(event.target.value))}
        >
          <option value="">{t("Choose")}</option>
          {missing.options.map((option) => (
            <option key={option.value} value={option.value}>
              {option.text}
            </option>
          ))}
        </select>
      </label>
    </div>
  );
}

/** How many of the modules left out are named before the rest are counted. */
const NAMED_MODULES = 4;

interface NetworkMapProps {
  survey: VehicleSurveySnapshot | null;
  /** The detail the car was described without, when modules turn on it. */
  missing?: MissingDetail | null;
  onDescribe?: (vehicle: VehicleDescription) => void;
  results: Record<string, ModuleReadSnapshot>;
  readingModule: string | null;
  selected: string | null;
  adapterReady: boolean;
  checking: { done: number; total: number } | null;
  checkable: number;
  includeHypothesis: boolean;
  /** The buses on which the last check got no answer at all. */
  silentBuses?: SilentBusNotice[];
  /** How far the last check got before the cable was gone. */
  cableLost?: { done: number; total: number } | null;
  onSelect: (ecuFamily: string) => void;
  onCheckAll: () => void;
  onCancelCheck: () => void;
  onIncludeHypothesisChange: (include: boolean) => void;
  /** The mileage survey (ADR-0024) is a whole-car action like the check. */
  mileageRunning: boolean;
  mileageBusy: boolean;
  onReadMileage: () => void;
  onStopMileage: () => void;
  /** The module passport (ADR-0027): every module's part numbers, once each. */
  passportRunning: boolean;
  passportBusy: boolean;
  onReadPassports: () => void;
  onStopPassports: () => void;
  /** The car configuration file (ADR-0028), read block by block. */
  ccfRunning: boolean;
  ccfBusy: boolean;
  onReadCcf: () => void;
  onStopCcf: () => void;
  /** Goes to the live readings, which stand far down the page. */
  onShowLiveReadings?: () => void;
  /**
   * What the car's configuration says of each optional module (ADR-0046),
   * and the rows it was read from; empty until the configuration is read.
   */
  presence?: ConfigurationPresence[];
  ccfReadings?: CcfReading[];
  /**
   * The modules behind a gateway (ADR-0036, amendment of 2026-12-17): read
   * from their own lane, in the service mode, apart from the check.
   */
  behindGateway?: SubNetworkReadSnapshot;
  /** What the answers of such modules were read through, by module. */
  throughGateway?: Record<string, SubNetworkModuleRead>;
  /** The gateway is in use, also by a run of the car before. */
  gatewayInUse?: boolean;
  /** Another run is using the adapter. */
  adapterBusy?: boolean;
  serviceMode?: boolean;
  serviceConsentOpen?: boolean;
  onAskServiceMode?: () => void;
  onReadBehindGateway?: (subNetwork: string) => void;
  onStopBehindGateway?: () => void;
}

function NodeIcon({ state }: { state: NodeState }) {
  switch (state) {
    case "reachable":
    case "answered":
      return (
        <svg viewBox="0 0 20 20" aria-hidden="true">
          <circle cx="10" cy="10" r="9" />
          <path d="M5.5 10.5l3 3 6-6" fill="none" strokeWidth="2.2" strokeLinecap="round" />
        </svg>
      );
    case "hypothesis":
      return (
        <svg viewBox="0 0 20 20" aria-hidden="true">
          <circle cx="10" cy="10" r="9" strokeDasharray="3 2.5" />
          <text x="10" y="14.5" textAnchor="middle" fontSize="11" fontWeight="700">
            ?
          </text>
        </svg>
      );
    case "reading":
      return (
        <svg viewBox="0 0 20 20" aria-hidden="true" className="node-icon--spin">
          <circle cx="10" cy="10" r="9" strokeDasharray="14 42" />
        </svg>
      );
    case "declined":
    case "failed":
      return (
        <svg viewBox="0 0 20 20" aria-hidden="true">
          <circle cx="10" cy="10" r="9" />
          <path d="M10 5.5v6M10 14.5v.5" fill="none" strokeWidth="2.2" strokeLinecap="round" />
        </svg>
      );
    case "silent":
      return (
        <svg viewBox="0 0 20 20" aria-hidden="true">
          <circle cx="10" cy="10" r="9" />
          <path d="M6.5 6.5l7 7M13.5 6.5l-7 7" fill="none" strokeWidth="2.2" strokeLinecap="round" />
        </svg>
      );
    case "fitted_silent":
      // Silent where the configuration says the module is fitted: worth a
      // look, not SDD's red fault.
      return (
        <svg viewBox="0 0 20 20" aria-hidden="true">
          <rect x="2" y="2" width="16" height="16" rx="2" />
          <path d="M10 5.5v6M10 14.5v.5" fill="none" strokeWidth="2.2" strokeLinecap="round" />
        </svg>
      );
    case "optional_silent":
    case "not_fitted":
    case "needs_wakeup":
      // SDD's own square for an optional module that did not answer; the
      // same neutral square for one SDD would have woken first.
      return (
        <svg viewBox="0 0 20 20" aria-hidden="true">
          <rect x="2" y="2" width="16" height="16" rx="2" />
          <path d="M6 10h8" fill="none" strokeWidth="2.2" strokeLinecap="round" />
        </svg>
      );
    default:
      return (
        <svg viewBox="0 0 20 20" aria-hidden="true">
          <circle cx="10" cy="10" r="9" />
          <path d="M6 10h8" fill="none" strokeWidth="2.2" strokeLinecap="round" />
        </svg>
      );
  }
}

const legend: Array<{ state: NodeState; text: string }> = [
  { state: "reachable", text: "documented route; can be read" },
  { state: "hypothesis", text: "route is a hypothesis; an answer confirms it" },
  { state: "unreachable", text: "not reachable from the adapter; the reason is shown" },
  { state: "answered", text: "answered a read-only request" },
  { state: "silent", text: "no answer within the timeout" },
  { state: "optional_silent", text: "optional on this car and silent: likely not fitted" },
  { state: "not_fitted", text: "silent, and the car's configuration says it is not fitted" },
  { state: "fitted_silent", text: "silent, though the car's configuration says it is fitted" },
  { state: "needs_wakeup", text: "silent until it is woken through another module's security, which ProwlOne does not open" },
  { state: "declined", text: "negative response or failed read" },
];

export function NetworkMap({
  survey,
  missing = null,
  onDescribe,
  results,
  readingModule,
  selected,
  adapterReady,
  checking,
  checkable,
  includeHypothesis,
  silentBuses = [],
  cableLost = null,
  onSelect,
  onCheckAll,
  onCancelCheck,
  onIncludeHypothesisChange,
  mileageRunning,
  mileageBusy,
  onReadMileage,
  onStopMileage,
  passportRunning,
  passportBusy,
  onReadPassports,
  onStopPassports,
  ccfRunning,
  ccfBusy,
  onReadCcf,
  onStopCcf,
  onShowLiveReadings,
  presence,
  ccfReadings = [],
  behindGateway,
  throughGateway,
  gatewayInUse = false,
  adapterBusy = false,
  serviceMode = false,
  serviceConsentOpen = false,
  onAskServiceMode,
  onReadBehindGateway,
  onStopBehindGateway,
}: NetworkMapProps) {
  const language = useLanguage();
  const modules: ModuleSurveyEntry[] = survey?.modules ?? [];
  const busy = checking !== null;
  return (
    <section className="network-map" aria-labelledby="network-title">
      {/*
        The actions have the width of the panel to themselves, and the option
        that modifies one of them stands under them rather than in front of
        them. Beside the heading there were 843 points for four buttons that
        need 912 in Russian, so the last one dropped to a line of its own and
        the row read as a mistake (the owner, 2026-09-18).
      */}
      <div className="section-heading">
        <div>
          <p className="eyebrow">{t("Every module the data knows")}</p>
          <h2 id="network-title">{t("Vehicle network")}</h2>
        </div>
      </div>
      <KeyRow>
          {busy ? (
            <button className="button button--secondary" type="button" onClick={onCancelCheck}>
              {t("Stop after this module ({done}/{total})", { done: checking.done, total: checking.total })}
            </button>
          ) : (
            <button
              className="button button--primary"
              type="button"
              onClick={onCheckAll}
              disabled={!adapterReady || checkable === 0 || gatewayInUse}
            >
              {t("Check all modules ({count})", { count: checkable })}
            </button>
          )}
          {mileageRunning ? (
            <button className="button button--secondary" type="button" onClick={onStopMileage}>
              {t("Stop")}
            </button>
          ) : (
            <button
              className="button button--secondary"
              type="button"
              onClick={onReadMileage}
              disabled={!adapterReady || survey === null || busy || mileageBusy || gatewayInUse}
            >
              {t("Mileage")}
            </button>
          )}
          {passportRunning ? (
            <button className="button button--secondary" type="button" onClick={onStopPassports}>
              {t("Stop")}
            </button>
          ) : (
            <button
              className="button button--secondary"
              type="button"
              onClick={onReadPassports}
              disabled={
                !adapterReady || survey === null || busy || passportBusy || mileageRunning || gatewayInUse
              }
            >
              {t("Module passports")}
            </button>
          )}
          {ccfRunning ? (
            <button className="button button--secondary" type="button" onClick={onStopCcf}>
              {t("Stop")}
            </button>
          ) : (
            <button
              className="button button--secondary"
              type="button"
              onClick={onReadCcf}
              disabled={
                !adapterReady ||
                survey === null ||
                busy ||
                ccfBusy ||
                mileageRunning ||
                passportRunning ||
                gatewayInUse
              }
            >
              {t("Configuration (CCF)")}
            </button>
          )}
          {onShowLiveReadings !== undefined ? (
            <button className="button button--secondary" type="button" onClick={onShowLiveReadings}>
              {t("Live readings")}
            </button>
          ) : null}
      </KeyRow>
      {!adapterReady ? (
        <p className="button-hint">
          {t("Connect the adapter first, in Preparation above: these buttons read the car through it.")}
        </p>
      ) : survey === null ? (
        <p className="button-hint">{t("Survey the vehicle first: the modules to ask come from it.")}</p>
      ) : null}
      {missing !== null && onDescribe !== undefined ? (
        <DetailNotice missing={missing} disabled={busy} onDescribe={onDescribe} />
      ) : null}
      {(survey?.hypothesis ?? 0) > 0 ? (
        <label className="check-option network-option">
          <input
            type="checkbox"
            checked={includeHypothesis}
            disabled={busy}
            onChange={(event) => onIncludeHypothesisChange(event.target.checked)}
          />
          <span>{t("Also try unverified routes")}</span>
        </label>
      ) : null}

      {survey === null ? (
        <p className="operation-copy">
          {t(
            "Describe the vehicle and survey it: every module the loaded data associates with it appears here on its bus, with what the adapter can do about it. Nothing is transmitted by the survey.",
          )}
        </p>
      ) : (
        <>
          <p className="operation-copy" role="status">
            {surveyCount(survey)}
            {!adapterReady
              ? t(" Connect and verify the adapter to read modules; the check sends one read-only fault-code request per module.")
              : t(" The check sends one read-only fault-code request per module and marks what answered.")}
          </p>
          {cableLost !== null ? (
            <p className="bus-notice" role="alert">
              {t(
                "The cable was disconnected and the check stopped: {done} of {total} modules were asked. Once the cable is connected again, start the check anew.",
                { done: cableLost.done, total: cableLost.total },
              )}
            </p>
          ) : null}
          {silentBuses.map((bus) => (
            <p key={bus.routeId} className="bus-notice" role="status">
              {silentBusText(bus)}
            </p>
          ))}
          <div className="lanes">
            {lanes(modules).map((lane) => {
              const behind = lane.modules.filter(readThroughGateway);
              return (
              <div key={lane.id} className={`lane lane--${lane.kind}`}>
                <div className="lane-label">
                  <strong>{lane.name}</strong>
                  <span>{lane.route}</span>
                </div>
                <ul className="lane-nodes" aria-label={t("{lane} modules", { lane: lane.name })}>
                  {lane.modules.map((module) => {
                    const status = nodeStatus(
                      module,
                      results[module.ecuFamily],
                      readingModule === module.ecuFamily,
                      configurationWord(module.ecuFamily, presence, ccfReadings),
                      throughGateway?.[module.ecuFamily],
                    );
                    const isSelected = selected === module.ecuFamily;
                    return (
                      <li key={module.ecuFamily}>
                        <button
                          type="button"
                          className={`node node--${status.state}${status.codes ? " node--codes" : ""}${isSelected ? " node--selected" : ""}`}
                          aria-pressed={isSelected}
                          aria-label={`${module.ecuFamily}: ${status.label}`}
                          title={status.detail}
                          onClick={() => onSelect(module.ecuFamily)}
                        >
                          <span className="node-icon">
                            <NodeIcon state={status.state} />
                          </span>
                          <span className="node-name">{module.ecuFamily}</span>
                          <span className="node-fullname">
                            {dataText(module.names, module.name, language) ?? ""}
                          </span>
                          <span className="node-state">{status.label}</span>
                        </button>
                      </li>
                    );
                  })}
                </ul>
                {lane.note !== null ? <p className="lane-note">{lane.note}</p> : null}
                {behind.length > 0 &&
                behindGateway !== undefined &&
                onAskServiceMode !== undefined &&
                onReadBehindGateway !== undefined &&
                onStopBehindGateway !== undefined ? (
                  <GatewayReading
                    modules={behind}
                    snapshot={behindGateway}
                    configuration={(ecuFamily) => configurationWord(ecuFamily, presence, ccfReadings)}
                    adapterReady={adapterReady}
                    busy={busy || adapterBusy || gatewayInUse}
                    serviceMode={serviceMode}
                    consentOpen={serviceConsentOpen}
                    onAskServiceMode={onAskServiceMode}
                    onStart={onReadBehindGateway}
                    onStop={onStopBehindGateway}
                  />
                ) : null}
              </div>
              );
            })}
          </div>
          <ul className="map-legend" aria-label={t("Legend")}>
            {legend
              .filter((entry) => entry.state !== "hypothesis" || (survey?.hypothesis ?? 0) > 0)
              .map((entry) => (
              <li key={entry.state} className={`legend-item node--${entry.state}`}>
                <span className="node-icon">
                  <NodeIcon state={entry.state} />
                </span>
                <span>{t(entry.text)}</span>
              </li>
            ))}
          </ul>
        </>
      )}
    </section>
  );
}
