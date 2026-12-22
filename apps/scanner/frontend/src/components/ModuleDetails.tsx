import { useState } from "react";
import { useHelpLanguage } from "../helpLanguage";
import { codeText, dataText, helpLines, parameterNote, sddText, t, useLanguage } from "../i18n";
import { KeyRow } from "./KeyRow";
import { ConfirmDialog } from "./ConfirmDialog";
import { DtcHelp } from "./DtcHelp";
import { HelpLanguageSwitch } from "./HelpLanguageSwitch";
import type { ModuleSurveyEntry, VehicleDescription } from "../library";
import {
  dtcStateWords,
  isFaultCodesRead,
  type ModuleReadKind,
  type ModuleReadSnapshot,
} from "../moduleRead";
import type { DtcClearSnapshot } from "../serviceMode";
import type { RoutineRunSnapshot, RoutineWithheld } from "../routineRun";
import { RoutineOutcome } from "./RoutineOutcome";
import { RoutineSteps } from "./RoutineSteps";
import { moduleReasons, moduleRoute, nodeStatus, routeText, type ConfigurationWord } from "../networkMap";
import { parameterName, parameterTexts, stateName } from "../parameterNames";
import { mayBeTheGateways, readThroughGateway, type SubNetworkModuleRead } from "../subNetworkRead";
import { withUnit } from "../units";
import { StatusBadge } from "./StatusBadge";
import { refusalText } from "../refusals";

interface ModuleDetailsProps {
  module: ModuleSurveyEntry | null;
  /** The car as described: it chooses a code's help. */
  vehicle: VehicleDescription;
  outcome: ModuleReadSnapshot | undefined;
  /** The module's codes as the one account of them holds them (2026-12-22): the clear is given on these. */
  codes?: ModuleReadSnapshot;
  /** What the car's configuration says of this module (ADR-0046), if it speaks of it. */
  configuration?: ConfigurationWord;
  /** The module as it was read through its gateway (ADR-0036, 2026-12-17). */
  throughGateway?: SubNetworkModuleRead;
  /** Modules behind a gateway are being read: nothing else is sent meanwhile. */
  gatewayInUse?: boolean;
  kind: ModuleReadKind;
  identifier: string;
  adapterReady: boolean;
  busy: boolean;
  saving: boolean;
  onKindChange: (kind: ModuleReadKind) => void;
  onIdentifierChange: (identifier: string) => void;
  onRead: () => void;
  onSaveReport: () => void;
  /** On the bench (ADR-0020) nothing is saved. */
  bench?: boolean;
  /** The service mode (ADR-0036): while it is on, the clear is offered
   *  under a module's fault codes once they have been read. */
  serviceMode?: boolean;
  /** The last clear, shown under the module it was made on. */
  clear?: DtcClearSnapshot;
  clearing?: boolean;
  onClearCodes?: (ecuFamily: string) => void;
  /**
   * The session's low-battery line (ADR-0030, 2026-09-19), repeated in the
   * confirmation of every operation that changes what a module holds: a
   * clear on a sagging rail can leave a module halfway.
   */
  batteryNotice?: string | null;
  /**
   * The on-demand self test (ADR-0036, step 2): offered under a test the
   * module's index and the ODST pack agree on, inside the service mode,
   * after one question; the run is the shell's and this shows it.
   */
  routineRun?: RoutineRunSnapshot;
  routineBusy?: boolean;
  onRunTest?: (ecuFamily: string, testId: string) => void;
  /** A reset of the reviewed table (ADR-0036, 2026-11-28): the module and the routine identifier. */
  onRunReset?: (ecuFamily: string, identifier: string) => void;
  onStopTest?: () => void;
}

/**
 * What a reset does, in one plain sentence by the kind the reviewed table
 * gives it (ADR-0036, 2026-11-28, decision 4): the person is an ordinary
 * user, and the question says what will change, not how it is sent.
 */
function resetSentence(kind: string): string {
  switch (kind) {
    case "LEARNED_VALUES":
      return t(
        "The module forgets what it has learned and learns it again as the car is driven; until then it may behave differently.",
      );
    case "COUNTER":
      return t("The counter starts again, as after the service it counts.");
    case "RECORD":
      return t("The record is erased and cannot be read back.");
    default:
      return "";
  }
}

/**
 * Why a test or a reset this application knows is not run on this module,
 * in SDD's own terms (ADR-0036, 2026-12-19).
 */
function withheldSentence(reason: RoutineWithheld): string {
  switch (reason) {
    case "PROTECTED_ACCESS":
      return t("SDD opens the module's security before it runs this. ProwlOne opens no module's security, so it is not run from here.");
    case "NO_PROCEDURE":
      return t("SDD names this and does not say how to run it, so it is not run from here.");
    case "SEVERAL_WAYS":
      return t("SDD runs this in more than one way, and the loaded data does not say which one applies.");
    case "ENGINE_NOT_STATED":
      return t("How SDD runs this depends on the engine. Choose the engine, and its variant where the list has one, in the vehicle description.");
    case "LIBRARY_OLDER":
      return t("Your copy of the library is older and does not hold SDD's data for this. Ask for a new copy.");
    case "NOT_OFFERED":
      return t("SDD's own menu does not offer this, so it is not run from here.");
    case "PART_OF_PROCEDURE":
      return t("SDD runs this only as one step of a larger procedure, so it is not run on its own from here.");
    case "CONFIGURATION_NOT_READ":
      return t("Whether SDD offers this depends on the car's configuration. Read the configuration first.");
  }
}

/**
 * What a clear came to (ADR-0036): the module's answer, the session it was
 * given in, and what the module said when read again - a code that returned
 * at once is a fault that is present, not one that was missed.
 */
function ClearOutcome({ clear }: { clear: DtcClearSnapshot }) {
  return (
    <div className={`clear-outcome clear-outcome--${clear.state.toLowerCase()}`} role="status">
      {clear.state === "CLEARED" ? (
        <p>
          <strong>{t("The module accepted the clear.")}</strong>
          {clear.session !== null ? ` ${t("in session {session}", { session: clear.session })}` : ""}
          {clear.routeValidation === "SYNTHETIC" ? ` · ${t("bench, synthetic")}` : ""}
        </p>
      ) : null}
      {clear.state === "REFUSED" ? (
        <p>
          <strong>{t("The module refused the clear: {refusal}", { refusal: refusalText(clear.refusal) })}</strong>
        </p>
      ) : null}
      {clear.state === "UNKNOWN" ? (
        <p>
          <strong>{t("No answer came to the clear: whether the module cleared is not known.")}</strong>
          {clear.error?.technicalDetails ? (
            <span className="module-validation"> {clear.error.technicalDetails}</span>
          ) : null}
        </p>
      ) : null}
      {clear.state === "FAILED" ? (
        <p>
          <strong>{t("The clear was not made.")}</strong>
          {clear.error !== null ? ` ${t(clear.error.message)}` : ""}
          {clear.error?.technicalDetails ? (
            <span className="module-validation"> {clear.error.technicalDetails}</span>
          ) : null}
        </p>
      ) : null}
      {clear.codesAfter !== null ? (
        clear.codesAfter.length === 0 ? (
          <p>{t("Read again: no codes reported.")}</p>
        ) : (
          <>
            <p>{t("Read again: {count} code(s) returned at once.", { count: clear.codesAfter.length })}</p>
            <ul className="clear-outcome-codes">
              {clear.codesAfter.map((dtc) => (
                <li key={`${dtc.code}-${dtc.failureType}`}>
                  <strong>{dtc.code}</strong>
                  {dtc.description !== null ? ` — ${dtc.description}` : ""}
                </li>
              ))}
            </ul>
          </>
        )
      ) : null}
      <p className="module-validation">
        {t("{count} code(s) were held before the clear; they stay in this session's report.", {
          count: clear.codesBefore.length,
        })}
      </p>
    </div>
  );
}


function tone(state: string): "positive" | "pending" | "negative" | "neutral" {
  switch (state) {
    case "reachable":
    case "answered":
      return "positive";
    case "hypothesis":
    case "reading":
      return "pending";
    case "silent":
    case "declined":
    case "failed":
      return "negative";
    default:
      return "neutral";
  }
}

export function ModuleDetails({
  module,
  vehicle,
  outcome,
  codes,
  configuration,
  throughGateway,
  gatewayInUse = false,
  kind,
  identifier,
  adapterReady,
  busy,
  saving,
  onKindChange,
  onIdentifierChange,
  onRead,
  onSaveReport,
  bench = false,
  serviceMode = false,
  clear,
  clearing = false,
  onClearCodes,
  batteryNotice = null,
  routineRun,
  routineBusy = false,
  onRunTest,
  onRunReset,
  onStopTest,
}: ModuleDetailsProps) {
  const language = useLanguage();
  // The one question before a clear (ADR-0036, decision 3).
  const [confirmClear, setConfirmClear] = useState(false);
  // And the one before a self test: the test it is for, or none.
  const [confirmTest, setConfirmTest] = useState<string | null>(null);
  const [confirmReset, setConfirmReset] = useState<string | null>(null);
  const [helpLanguage] = useHelpLanguage(language);
  if (module === null) {
    return (
      <section className="module-details" aria-labelledby="module-details-title">
        <div className="section-heading">
          <div>
            <p className="eyebrow">{t("Module")}</p>
            <h2 id="module-details-title">{t("Choose a module")}</h2>
          </div>
        </div>
        <p className="operation-copy">
          {t(
            "Pick a module on the network map to see how it is reached, what it can be asked, and to read its fault codes or one identifier. Every request is read-only.",
          )}
        </p>
        <button className="button button--primary" type="button" disabled>
          {t("Read")}
        </button>
      </section>
    );
  }

  const route = moduleRoute(module);
  const status = nodeStatus(module, outcome, busy, configuration, throughGateway);
  const readable = route !== "none";
  // A routine is confirmed on what was read of the car, and names that read's link (the re-audit of
  // 2026-12-22): with nothing read of the module there is nothing to name, and its keys wait.
  const readOfTheCar = outcome !== undefined && outcome.link !== 0;
  // The module's codes: read and known, or not known since a clear or a routine that may have changed them (2026-12-22).
  const codesKnown = codes !== undefined && isFaultCodesRead(codes);
  const codesUnknown = codes !== undefined && codes.state === "FAILED" && codes.error === null;
  // A module on a K-line is read over its own protocol (ADR-0029): the
  // operations are that protocol's, and there is no identifier to choose.
  const serial = module.protocol === "DS2" || module.protocol === "KW2000";
  const canRead =
    adapterReady &&
    !busy &&
    !gatewayInUse &&
    readable &&
    (serial || kind === "FAULT_CODES" || identifier !== "");
  const reasons = moduleReasons(module);

  return (
    <section className="module-details" aria-labelledby="module-details-title">
      <div className="section-heading section-heading--action">
        <div>
          <p className="eyebrow">{t("Module")}</p>
          <h2 id="module-details-title">{module.ecuFamily}</h2>
          {dataText(module.names, module.name, language) !== null ? (
            <p className="module-fullname">{dataText(module.names, module.name, language)}</p>
          ) : null}
        </div>
        <StatusBadge tone={status.codes ? "pending" : tone(status.state)}>{status.label}</StatusBadge>
      </div>
      <p className="operation-copy">{status.detail}</p>

      <dl className="detail-list detail-list--compact">
        <div>
          <dt>{t("Bus")}</dt>
          <dd>{module.logicalNetwork ?? t("not recorded")}</dd>
        </div>
        <div>
          <dt>{t("Adapter route")}</dt>
          <dd>
            {routeText(module)}
            {module.routeValidation !== "" ? (
              <div className="module-validation">{module.routeValidation}</div>
            ) : null}
          </dd>
        </div>
        {module.requestId !== null && module.responseId !== null ? (
          <div>
            <dt>{t("Addresses")}</dt>
            <dd>
              <code>
                {module.requestId} → {module.responseId}
              </code>
            </dd>
          </div>
        ) : null}
        <div>
          <dt>{t("Protocol")}</dt>
          <dd>{module.protocol ?? t("not recorded")}</dd>
        </div>
        <div>
          <dt>{t("Readable identifiers")}</dt>
          <dd>{module.readableIdentifiers.length}</dd>
        </div>
      </dl>
      {reasons.length > 0 ? (
        <ul className="module-reasons">
          {reasons.map((reason) => (
            <li key={reason}>{reason}</li>
          ))}
        </ul>
      ) : null}

      {readable ? (
        <>
          <div className="field-stack">
            <label className="field">
              <span>{t("Operation")}</span>
              <select
                name="readOperation"
                value={kind}
                onChange={(event) => onKindChange(event.target.value as ModuleReadKind)}
              >
                {serial ? (
                  <>
                    <option value="FAULT_CODES">{t("Fault memory")}</option>
                    {module.protocol === "DS2" ? (
                      <option value="IDENTIFIER">{t("What the module says it is")}</option>
                    ) : null}
                  </>
                ) : (
                  <>
                    <option value="FAULT_CODES">{t("Fault codes")}</option>
                    {/*
                      "Identifier" named the address and not the thing at it,
                      so the closed list said nothing about what the operation
                      would bring back (the owner, 2026-09-18: "хочеться
                      зрозуміти що ми ідентифікуємо"). The option now says
                      what you get; the number is in the list under it.
                    */}
                    <option value="IDENTIFIER">{t("One value the module holds")}</option>
                  </>
                )}
              </select>
            </label>
            {kind === "IDENTIFIER" && !serial ? (
              <label className="field">
                <span>{t("Which value")}</span>
                <select
                  name="readIdentifier"
                  value={identifier}
                  onChange={(event) => onIdentifierChange(event.target.value)}
                >
                  <option value="">{t("Choose a value")}</option>
                  {module.readableIdentifiers.map((entry) => (
                    <option key={entry.identifier} value={entry.identifier}>
                      {entry.identifier} —{" "}
                      {entry.parameters
                        .map((name, index) => parameterName(name, parameterTexts(entry, index)))
                        .join(", ")}
                    </option>
                  ))}
                </select>
              </label>
            ) : null}
          </div>
          <KeyRow>
            <button
              className="button button--primary"
              type="button"
              onClick={onRead}
              disabled={!canRead}
            >
              {busy ? t("Reading…") : t("Read")}
            </button>
            <button
              className="button button--secondary"
              type="button"
              onClick={onSaveReport}
              disabled={bench || outcome === undefined || !outcome.reportAvailable || saving || busy}
            >
              {saving ? t("Saving…") : t("Save read report")}
            </button>
          </KeyRow>
          {bench ? (
            <p className="button-hint" role="note">
              {t("Bench: nothing is saved.")}
            </p>
          ) : null}
          {route === "hypothesis" ? (
            <p className="button-hint" role="note">
              {t(
                "This module's route is an unverified hypothesis. The request is read-only; an answer confirms the route, silence refutes it. Either way, save the report.",
              )}
            </p>
          ) : null}
          {module.wake !== undefined && module.wake !== null ? (
            <p className="button-hint" role="note">
              {t(
                "SDD wakes this module through {module}, whose security it opens first. ProwlOne opens no module's security, so expect no answer.",
                { module: module.wake.module },
              )}
            </p>
          ) : null}
          {!adapterReady ? (
            <p className="button-hint">{t("Connect and verify MongoosePro JLR to enable reads.")}</p>
          ) : null}
        </>
      ) : readThroughGateway(module) ? null : (
        <button className="button button--primary" type="button" disabled>
          {t("Read")}
        </button>
      )}

      {outcome !== undefined && outcome.error !== null ? (
        <div className="error-banner diagnostic-error" role="alert">
          <h3>{outcome.error.message}</h3>
          {outcome.error.technicalDetails !== null ? (
            <details>
              <summary>{t("Technical details")}</summary>
              <code>{outcome.error.technicalDetails}</code>
            </details>
          ) : null}
        </div>
      ) : null}

      {throughGateway !== undefined && throughGateway.outcome === "ANSWERED" ? (
        <p className="survey-summary">
          {throughGateway.partNumber !== null
            ? t("Part number {number}, read through {gateway}.", {
                number: throughGateway.partNumber,
                gateway: throughGateway.gateway,
              })
            : null}
          {throughGateway.toldApart ? null : ` ${mayBeTheGateways(throughGateway)}`}
        </p>
      ) : null}
      {outcome !== undefined && outcome.state === "SUCCEEDED" && outcome.parameters.length > 0 ? (
        <table className="module-table">
          <thead>
            <tr>
              <th scope="col">{t("Parameter")}</th>
              <th scope="col">{t("Value")}</th>
              <th scope="col">{t("Note")}</th>
            </tr>
          </thead>
          <tbody>
            {outcome.parameters.map((parameter) => (
              <tr key={parameter.name}>
                <td>{parameterName(parameter.name, parameter.nameTexts)}</td>
                <td>
                  {parameter.state !== null ? (
                    <>
                      <strong>{stateName(parameter.state, parameter.stateTexts)}</strong>
                      <div className="module-validation">
                        {parameter.value === null ? "—" : withUnit(parameter.value, parameter.unit)}
                      </div>
                    </>
                  ) : (
                    <strong>
                      {parameter.value === null ? "—" : withUnit(parameter.value, parameter.unit)}
                    </strong>
                  )}
                </td>
                <td>{parameter.note !== null ? parameterNote(parameter.note) : ""}</td>
              </tr>
            ))}
          </tbody>
        </table>
      ) : null}
      {codesKnown && codes !== undefined ? (
        <>
          {codes.dtcs.length > 0 ? (
            <table className="module-table">
              <thead>
                <tr>
                  <th scope="col">{t("Fault code")}</th>
                  <th scope="col">{t("Description")}</th>
                  <th scope="col">{t("Failure type")}</th>
                  <th scope="col">{t("Status")}</th>
                </tr>
              </thead>
              <tbody>
                {codes.dtcs.map((dtc) => {
                  const wording = codeText(
                    dtc.descriptionTexts,
                    dtc.description,
                    language,
                    dtc.descriptionDataTexts,
                    helpLanguage,
                  );
                  return (
                  <tr key={`${dtc.code}-${dtc.failureType}`}>
                    <td>
                      <strong>{dtc.code}</strong>
                    </td>
                    <td>
                      {wording.shown ?? t("No wording in the loaded data")}
                      {wording.original !== null ? (
                        <div className="module-validation">{wording.original}</div>
                      ) : null}
                      {dtc.descriptionScope === "generic" ? (
                        <div className="module-validation">{t("generic wording")}</div>
                      ) : null}
                      <DtcHelp dtc={dtc} ecuFamily={codes.ecuFamily} vehicle={vehicle} />
                    </td>
                    <td>
                      <code>{dtc.failureType}</code>
                      {sddText(dtc.failureTypeTexts, dtc.failureTypeText, helpLanguage) !== null ? (
                        <div className="module-validation">
                          {sddText(dtc.failureTypeTexts, dtc.failureTypeText, helpLanguage)}
                        </div>
                      ) : null}
                    </td>
                    <td>
                      {t(dtcStateWords(dtc).word)}
                      {dtcStateWords(dtc).lamp ? ` · ${t("warning lamp on")}` : ""}
                      {dtc.status !== "" ? (
                        <div className="module-validation">
                          <code>{dtc.status}</code>
                        </div>
                      ) : null}
                    </td>
                  </tr>
                  );
                })}
              </tbody>
            </table>
          ) : codes.negativeResponse === null && codes.dataHex === null ? (
            <p className="survey-summary">{t("No fault codes reported.")}</p>
          ) : null}
          {serviceMode && readable && onClearCodes !== undefined && codesKnown ? (
            <div className="mode-operation">
              <button
                className="button button--service"
                type="button"
                disabled={
                  clearing ||
                  busy ||
                  gatewayInUse ||
                  !adapterReady ||
                  routineBusy ||
                  routineRun?.state === "RUNNING"
                }
                onClick={() => setConfirmClear(true)}
              >
                {clearing ? t("Clearing…") : t("Clear the fault codes")}
              </button>
              <span className="button-hint">
                {t("SERVICE_ROUTINE · the codes above stay in this session's report; the module is read again afterwards.")}
              </span>
            </div>
          ) : null}
          {confirmClear ? (
            <ConfirmDialog
              title={t("Clear the fault codes of {module}", { module: module.ecuFamily })}
              confirmLabel={t("Clear the codes of {module}", { module: module.ecuFamily })}
              cancelLabel={t("Cancel")}
              onConfirm={() => {
                setConfirmClear(false);
                onClearCodes?.(module.ecuFamily);
              }}
              onCancel={() => setConfirmClear(false)}
            >
              <p>
                <strong>{module.ecuFamily}</strong>
                {dataText(module.names, module.name, language) !== null
                  ? ` — ${dataText(module.names, module.name, language)}`
                  : ""}
              </p>
              <p>{t("Operation: clear the fault codes · class SERVICE_ROUTINE")}</p>
              <p>
                {t("{count} code(s) will be erased from the module. They stay in this session's report.", {
                  count: codes.dtcs.length,
                })}
              </p>
              {batteryNotice !== null ? (
                <p className="battery-precondition">{batteryNotice}</p>
              ) : null}
              <p>{t("The car stands still, the ignition is on, the engine is off.")}</p>
              <p>{t("After a positive answer the codes are read again at once.")}</p>
            </ConfirmDialog>
          ) : null}
        </>
      ) : null}
      {codesUnknown ? <p className="survey-summary">{t("The module's codes are not known now: read them again.")}</p> : null}
      {clear !== undefined && clear.state !== "IDLE" && clear.ecuFamily === module.ecuFamily ? (
        <ClearOutcome clear={clear} />
      ) : null}
      {outcome !== undefined && outcome.state === "SUCCEEDED" ? (
        <>
          <details className="technical-details">
            <summary>{t("Exchange as it happened")}</summary>
            <dl className="detail-list detail-list--compact">
              <div>
                <dt>{t("Module")}</dt>
                <dd>
                  {outcome.ecuFamily} on {outcome.routeId}
                  {outcome.routeValidation !== "" ? ` (${outcome.routeValidation})` : ""}
                </dd>
              </div>
              <div>
                <dt>{t("Request")}</dt>
                <dd>
                  <code>{outcome.requestHex}</code> — {outcome.operation}
                </dd>
              </div>
              <div>
                <dt>{t("Answer")}</dt>
                <dd>
                  {outcome.responder ?? "—"}: <code>{outcome.rawResponseHex ?? "—"}</code>
                  {outcome.pendingResponses > 0
                    ? ` ${t("after {count} response-pending", { count: outcome.pendingResponses })}`
                    : ""}
                </dd>
              </div>
              {outcome.negativeResponse !== null ? (
                <div>
                  <dt>{t("Declined")}</dt>
                  <dd>{refusalText(outcome.negativeResponse)}</dd>
                </div>
              ) : null}
              {outcome.dataHex !== null ? (
                <div>
                  <dt>{t("Data")}</dt>
                  <dd>
                    <code>{outcome.dataHex}</code>
                  </dd>
                </div>
              ) : null}
            </dl>
          </details>
        </>
      ) : null}
      {/* Reference, not an action: what the module declares it can be
          asked to do stands after what was actually read, so the read
          button keeps its place beside the identifier that feeds it. */}
          {module.selfTests.length > 0 ? (
            <details className="self-tests">
              <summary>{t("Self tests this module declares")}</summary>
              <p className="module-validation">
                {t(
                  "A module can test itself: it checks its own circuits and writes what it finds into its fault codes. The service mode starts the test; this list says which tests SDD has for the module.",
                )}
              </p>
              <HelpLanguageSwitch />
              <ul className="self-test-list">
                {module.selfTests.map((test) => (
                  <li key={test.testId}>
                    <div className="self-test-head">
                      <strong>{test.name}</strong>
                      <span className="module-validation">
                        {t("test {id}", { id: test.testId })}
                        {test.modelYears.length === 0
                          ? ""
                          : ` · ${test.modelYears.join(", ")}`}
                        {test.timeMs === null
                          ? ""
                          : ` · ${t("{seconds} s", { seconds: Math.round(test.timeMs / 1000) })}`}
                        {` · ${test.safetyClass}`}
                      </span>
                    </div>
                    {helpLines(test.descriptionTexts, test.description, helpLanguage).map(
                      (line, index) => (
                        <p className="self-test-line" key={`${test.testId}-${index}`}>
                          {line}
                        </p>
                      ),
                    )}
                    {(test.withheld ?? null) !== null ? (
                      <p className="module-validation">{withheldSentence(test.withheld as RoutineWithheld)}</p>
                    ) : null}
                    {serviceMode && readable && onRunTest !== undefined && (test.run ?? null) !== null ? (
                      <div className="mode-operation">
                        <button
                          className="button button--service"
                          type="button"
                          disabled={
                            routineBusy ||
                            busy ||
                            clearing ||
                            gatewayInUse ||
                            !adapterReady ||
                            !readOfTheCar ||
                            routineRun?.state === "RUNNING"
                          }
                          onClick={() => setConfirmTest(test.testId)}
                        >
                          {t("Run the test")}
                        </button>
                        {!readOfTheCar ? <span className="button-hint">{t("Read the module first.")}</span> : null}
                        <span className="button-hint">
                          {t("SERVICE_ROUTINE · takes {seconds} s", {
                            seconds: Math.max(1, Math.round((test.run?.timeMs ?? 0) / 1000)),
                          })}
                        </span>
                      </div>
                    ) : null}
                    {routineRun !== undefined &&
                    routineRun.state !== "IDLE" &&
                    routineRun.ecuFamily === module.ecuFamily &&
                    routineRun.testId === test.testId ? (
                      <RoutineOutcome run={routineRun} onStop={onStopTest} />
                    ) : null}
                    {confirmTest === test.testId ? (
                      <ConfirmDialog
                        title={t("Run the self test on {module}", { module: module.ecuFamily })}
                        confirmLabel={t("Run the test {name} on {module}", {
                          name: test.name,
                          module: module.ecuFamily,
                        })}
                        cancelLabel={t("Cancel")}
                        onConfirm={() => {
                          setConfirmTest(null);
                          onRunTest?.(module.ecuFamily, test.testId);
                        }}
                        onCancel={() => setConfirmTest(null)}
                      >
                        <p>
                          <strong>{module.ecuFamily}</strong>
                          {dataText(module.names, module.name, language) !== null
                            ? ` — ${dataText(module.names, module.name, language)}`
                            : ""}
                          {` · ${test.name}`}
                        </p>
                        <p>{t("Operation: run the routine {routine} · class SERVICE_ROUTINE", { routine: "0x0202" })}</p>
                        {helpLines(test.descriptionTexts, test.description, helpLanguage).map(
                          (line, index) => (
                            <p key={`${test.testId}-q-${index}`}>{line}</p>
                          ),
                        )}
                        <p>
                          {t("It takes {time} s. Once it is over the codes are read again: what is new there is what the test found.", {
                            time: Math.max(1, Math.round((test.run?.timeMs ?? 0) / 1000)),
                          })}
                        </p>
                        {batteryNotice !== null ? (
                          <p className="battery-precondition">{batteryNotice}</p>
                        ) : null}
                      </ConfirmDialog>
                    ) : null}
                  </li>
                ))}
              </ul>
            </details>
          ) : null}
          {(module.acceptedOperations ?? []).length > 0 ? (
            <details className="accepted-operations">
              <summary>{t("What this module will accept")}</summary>
              <p className="module-validation">
                {t(
                  "What SDD lists for this module: values it takes, outputs it can be told to drive, routines it runs itself. From here the service mode runs the resets that carry a key, as SDD runs them, and nothing else in the list.",
                )}
              </p>
              {/*
                The names are SDD's, from its module files, and SDD writes
                them in English only. ADR-0034 closed translating SDD's text
                by anyone, so the block says why these stay English rather
                than leaving a Ukrainian or Russian reader to wonder why the
                language switch above did not reach them (the owner,
                2026-09-18: "не перекладає весь текст під рожевим").
              */}
              <p className="module-validation">
                {t("The names are SDD's own, and SDD writes them in English only; the data carries no other language for them.")}
              </p>
              <ul className="accepted-operation-list">
                {(module.acceptedOperations ?? []).map((operation) => (
                  <li key={`${operation.kind}-${operation.identifier}`}>
                    <div className="accepted-operation-head">
                      <strong>{operation.name ?? operation.identifier}</strong>
                      <span className="module-validation">
                        {[
                          operation.identifier,
                          operation.service === null
                            ? null
                            : t("service {service}", { service: operation.service }),
                          operation.sessions.length === 0
                            ? null
                            : t("session {sessions}", {
                                sessions: operation.sessions.join(", "),
                              }),
                          operation.security === null
                            ? null
                            : t("security {level}", { level: operation.security }),
                          operation.maxRunTime === null
                            ? null
                            : t("up to {seconds} s", { seconds: operation.maxRunTime }),
                          operation.safetyClass,
                        ]
                          .filter((part) => part !== null)
                          .join(" · ")}
                      </span>
                    </div>
                    {/* One number, two names in SDD's documents (ADR-0036,
                        amended 2026-12-15): the module knows the number, so
                        the row says both names and offers no key. */}
                    {(operation.otherNames ?? []).length > 0 ? (
                      <p className="module-validation">
                        {t("SDD also calls this number “{names}”, so it cannot be run.", {
                          names: (operation.otherNames ?? []).join("; "),
                        })}
                      </p>
                    ) : null}
                    {/* A reset this application knows and does not run on this
                        module: the reason, from SDD's own data (ADR-0036,
                        2026-12-19). */}
                    {(operation.withheld ?? null) !== null ? (
                      <p className="module-validation">{withheldSentence(operation.withheld as RoutineWithheld)}</p>
                    ) : null}
                    {/* A reset the reviewed table covers (ADR-0036, 2026-11-28):
                        one key inside the service mode, one plain question,
                        the answer as the module gave it. */}
                    {serviceMode &&
                    readable &&
                    onRunReset !== undefined &&
                    operation.kind === "ROUTINE" &&
                    (operation.runnable ?? null) !== null ? (
                      <div className="mode-operation">
                        <button
                          className="button button--service"
                          type="button"
                          disabled={
                            routineBusy ||
                            busy ||
                            clearing ||
                            gatewayInUse ||
                            !adapterReady ||
                            !readOfTheCar ||
                            routineRun?.state === "RUNNING"
                          }
                          onClick={() => setConfirmReset(operation.identifier)}
                        >
                          {t("Run the routine")}
                        </button>
                        {!readOfTheCar ? <span className="button-hint">{t("Read the module first.")}</span> : null}
                        <span className="button-hint">
                          {t("SERVICE_ROUTINE · takes {seconds} s", {
                            seconds: Math.max(1, Math.round((operation.run?.timeMs ?? 0) / 1000)),
                          })}
                        </span>
                      </div>
                    ) : null}
                    {routineRun !== undefined &&
                    routineRun.state !== "IDLE" &&
                    !routineRun.screen &&
                    routineRun.ecuFamily === module.ecuFamily &&
                    routineRun.routine === operation.identifier ? (
                      <RoutineOutcome
                        run={routineRun}
                        plan={operation.run}
                        onStop={onStopTest}
                      />
                    ) : null}
                    {confirmReset === operation.identifier ? (
                      <ConfirmDialog
                        title={t("Run {name} on {module}", {
                          name: operation.name ?? operation.identifier,
                          module: module.ecuFamily,
                        })}
                        confirmLabel={t("Run {name} on {module}", {
                          name: operation.name ?? operation.identifier,
                          module: module.ecuFamily,
                        })}
                        cancelLabel={t("Cancel")}
                        onConfirm={() => {
                          setConfirmReset(null);
                          onRunReset?.(module.ecuFamily, operation.identifier);
                        }}
                        onCancel={() => setConfirmReset(null)}
                      >
                        <p>
                          <strong>{module.ecuFamily}</strong>
                          {dataText(module.names, module.name, language) !== null
                            ? ` — ${dataText(module.names, module.name, language)}`
                            : ""}
                          {` · ${operation.name ?? operation.identifier}`}
                        </p>
                        <p>{resetSentence(operation.runnable ?? "")}</p>
                        {operation.run ? <RoutineSteps run={operation.run} /> : null}
                        <p>
                          {t("Operation: run the routine {routine} · class SERVICE_ROUTINE", {
                            routine: operation.identifier,
                          })}
                        </p>
                        {batteryNotice !== null ? (
                          <p className="battery-precondition">{batteryNotice}</p>
                        ) : null}
                      </ConfirmDialog>
                    ) : null}
                  </li>
                ))}
              </ul>
            </details>
          ) : null}
    </section>
  );
}
