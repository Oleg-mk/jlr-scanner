import { useHelpLanguage } from "../helpLanguage";
import { codeText, t, useLanguage } from "../i18n";
import type { RoutineRunPlan, RoutineRunSnapshot } from "../routineRun";
import { StepsAfter } from "./RoutineSteps";
import { refusalText } from "../refusals";

interface RoutineOutcomeProps {
  run: RoutineRunSnapshot;
  /** How SDD runs a reset, with what it has done after it; none for a test. */
  plan?: RoutineRunPlan | null;
  onStop?: () => void;
}

/**
 * What a run came to, in one line: the verdict where SDD asks the module for
 * one and reads it, and otherwise that the test or the reset has had its run.
 */
function ending(run: RoutineRunSnapshot): string {
  switch (run.verdict ?? null) {
    case "PASSED":
      return run.screen ? t("The test passed.") : t("The module confirms it: done.");
    case "FAILED":
      return run.screen ? t("The module says the test failed.") : t("The module says it did not work.");
    case "ABORTED":
      return run.screen ? t("The module broke the test off.") : t("The module broke it off.");
    default:
      return run.screen ? t("The test has run.") : t("Done: the module accepted it.");
  }
}

/**
 * What a self test or a reset came to (ADR-0036, step 2): running, with the
 * seconds it has run of the seconds SDD gives it and, for a test, the one
 * key that stops it; then what the module said of it, with its bytes beside
 * - or its refusal by name, or the stop, or the time that ran out. Every
 * exchange of the run is behind a spoiler, as a read's is. Once the run has
 * ended the shell reads the module's codes again; the codes that were not
 * there before are what the test found, listed under the answer. A reset that
 * is done says what SDD has done after it, which is the person's to do.
 */
export function RoutineOutcome({ run, plan = null, onStop }: RoutineOutcomeProps) {
  const language = useLanguage();
  const [helpLanguage] = useHelpLanguage(language);
  const seconds = (ms: number) => Math.round(ms / 1000);
  return (
    <div className={`clear-outcome routine-outcome routine-outcome--${run.state.toLowerCase()}`} role="status">
      {run.state === "RUNNING" ? (
        <div className="mode-operation">
          <strong>
            {run.elapsedMs > run.timeMs
              ? t("Waiting for the module's answer…")
              : t("Running: {elapsed} s of {time} s", {
                  elapsed: seconds(run.elapsedMs),
                  time: seconds(run.timeMs),
                })}
          </strong>
          {run.screen && onStop !== undefined ? (
            <button className="button button--quiet" type="button" onClick={onStop}>
              {t("Stop the test")}
            </button>
          ) : null}
        </div>
      ) : null}
      {run.state === "COMPLETED" ? (
        <>
          <p>
            <strong>{ending(run)}</strong>
            {` ${t("{seconds} s", { seconds: seconds(run.elapsedMs) })}`}
            {run.routeValidation === "SYNTHETIC" ? ` · ${t("bench, synthetic")}` : ""}
          </p>
          {run.refusal !== null ? (
            <p>{t("Asked for its result, the module gave none: {refusal}", { refusal: refusalText(run.refusal) })}</p>
          ) : null}
          {run.resultHex !== null && run.resultHex !== "" ? (
            <p className="module-validation">
              {t("The module answered: {result}", { result: run.resultHex })}
              {run.session !== null ? ` ${t("in session {session}", { session: run.session })}` : ""}
            </p>
          ) : null}
        </>
      ) : null}
      {run.state !== "RUNNING" && run.unanswered > 0 ? (
        <p className="module-validation">
          {t("The module was silent while it ran: {count} time(s).", { count: run.unanswered })}
        </p>
      ) : null}
      {run.state === "REFUSED" ? (
        <p>
          <strong>
            {run.screen
              ? t("The module refused the test: {refusal}", { refusal: refusalText(run.refusal) })
              : t("The module refused the routine: {refusal}", { refusal: refusalText(run.refusal) })}
          </strong>
        </p>
      ) : null}
      {run.state === "STOPPED" ? (
        <p>
          <strong>{t("Stopped by you.")}</strong>
          {` · ${t("{seconds} s", { seconds: seconds(run.elapsedMs) })}`}
        </p>
      ) : null}
      {run.state === "TIMED_OUT" ? (
        <p>
          <strong>{t("The module gave no result in {timeout} s.", { timeout: seconds(run.timeoutMs) })}</strong>
        </p>
      ) : null}
      {run.state === "UNKNOWN" ? (
        <p>
          <strong>
            {run.screen
              ? t("Whether the test ran is not known: the module did not answer its start, or the cable was put to the car again under it.")
              : t("Whether the routine ran is not known: the module did not answer its start, or the cable was put to the car again under it.")}
          </strong>
          {run.error?.technicalDetails ? (
            <span className="module-validation"> {run.error.technicalDetails}</span>
          ) : null}
        </p>
      ) : null}
      {run.state === "FAILED" ? (
        <p>
          <strong>{run.screen ? t("The test was not run.") : t("The routine was not run.")}</strong>
          {run.error !== null ? ` ${t(run.error.message)}` : ""}
          {run.error?.technicalDetails ? (
            <span className="module-validation"> {run.error.technicalDetails}</span>
          ) : null}
        </p>
      ) : null}
      {run.codesAfter !== null && run.codesBefore === null ? (
        <p>
          {t("The module holds {count} code(s) now; which of them are new is not known: its codes were not read before the run.", {
            count: run.codesAfter.length,
          })}
        </p>
      ) : null}
      {run.codesAfter !== null && run.codesBefore !== null && run.codesFound.length > 0 ? (
        <>
          <p>
            <strong>
              {run.screen
                ? t("What the test found: {count} code(s)", { count: run.codesFound.length })
                : t("Codes after the routine that were not there before: {count}", {
                    count: run.codesFound.length,
                  })}
            </strong>
          </p>
          <ul className="clear-outcome-codes">
            {run.codesFound.map((dtc) => {
              const wording = codeText(
                dtc.descriptionTexts,
                dtc.description,
                language,
                dtc.descriptionDataTexts,
                helpLanguage,
              );
              return (
                <li key={`${dtc.code}-${dtc.failureType}`}>
                  <strong>{dtc.code}</strong> {wording.shown ?? t("No wording in the loaded data")}
                </li>
              );
            })}
          </ul>
        </>
      ) : null}
      {run.codesAfter !== null && run.codesBefore !== null && run.codesFound.length === 0 ? (
        <p>
          {run.screen
            ? t("The test logged no new code; the module holds {count} code(s).", {
                count: run.codesAfter.length,
              })
            : t("No new code after the routine; the module holds {count} code(s).", {
                count: run.codesAfter.length,
              })}
        </p>
      ) : null}
      {run.state === "COMPLETED" && plan !== null ? <StepsAfter title={t("What to do now")} run={plan} /> : null}
      {run.exchanges.length > 0 ? (
        <details className="technical-details">
          <summary>{t("Exchange as it happened")}</summary>
          <ul className="clear-outcome-codes">
            {run.exchanges.map(([request, response], index) => (
              <li key={`${index}-${request}`}>
                <code>{request}</code> → <code>{response}</code>
              </li>
            ))}
          </ul>
        </details>
      ) : null}
    </div>
  );
}
