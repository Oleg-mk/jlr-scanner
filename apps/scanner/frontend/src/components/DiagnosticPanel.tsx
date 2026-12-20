import { t, useLanguage } from "../i18n";
import { wentUnanswered, type DiagnosticSnapshot } from "../diagnostic";
import { KeyRow } from "./KeyRow";
import { StatusBadge } from "./StatusBadge";
import { Unanswered } from "./Unanswered";

interface DiagnosticPanelProps {
  snapshot: DiagnosticSnapshot;
  adapterReady: boolean;
  saving: boolean;
  onRead: () => void;
  onSaveReport: () => void;
  /** On the bench (ADR-0020) nothing is saved. */
  bench?: boolean;
}

function badge(snapshot: DiagnosticSnapshot) {
  switch (snapshot.state) {
    case "READY":
      return <StatusBadge tone="positive">{t("Ready")}</StatusBadge>;
    case "RUNNING":
      return <StatusBadge tone="pending">{t("Reading…")}</StatusBadge>;
    case "SUCCEEDED":
      return <StatusBadge tone="positive">{t("Complete")}</StatusBadge>;
    case "FAILED":
      return wentUnanswered(snapshot.error) ? (
        <StatusBadge tone="neutral">{t("No answer")}</StatusBadge>
      ) : (
        <StatusBadge tone="negative">{t("Failed")}</StatusBadge>
      );
    default:
      return <StatusBadge tone="neutral">{t("Adapter required")}</StatusBadge>;
  }
}

export function DiagnosticPanel({
  snapshot,
  adapterReady,
  saving,
  onRead,
  onSaveReport,
  bench = false,
}: DiagnosticPanelProps) {
  useLanguage();
  const running = snapshot.state === "RUNNING";
  return (
    <section className="diagnostic-panel" aria-labelledby="diagnostic-title">
      <div className="section-heading section-heading--action">
        <div>
          <p className="eyebrow">{t("Standard OBD-II read")}</p>
          <h2 id="diagnostic-title">{t("Engine calibration identifier")}</h2>
        </div>
        {badge(snapshot)}
      </div>

      <p className="operation-copy">
        {t(
          "Asks the engine module for its calibration identifier with a standard OBD-II request (mode 09) on hs-can, the same on every car with CAN diagnostics. Nothing is transmitted until you press the button.",
        )}
      </p>

      {wentUnanswered(snapshot.error) ? (
        <Unanswered details={snapshot.error?.technicalDetails ?? null} />
      ) : snapshot.error !== null ? (
        <div className="error-banner diagnostic-error" role="alert">
          <h3>{snapshot.error.message}</h3>
          <p>{t("Review the adapter connection and save the report for support.")}</p>
          {snapshot.error.technicalDetails !== null ? (
            <details>
              <summary>{t("Technical details")}</summary>
              <code>{snapshot.error.technicalDetails}</code>
            </details>
          ) : null}
        </div>
      ) : null}

      <div className="diagnostic-result" aria-live="polite">
        <span>{t("Result")}</span>
        <strong>
          {snapshot.calibrationId === null
            ? "Calibration ID: —"
            : `Calibration ID: ${snapshot.calibrationId}`}
        </strong>
      </div>

      <KeyRow>
        <button
          className="button button--primary"
          type="button"
          onClick={onRead}
          disabled={!adapterReady || running}
        >
          {running ? t("Reading…") : t("Read Calibration ID")}
        </button>
        <button
          className="button button--secondary"
          type="button"
          onClick={onSaveReport}
          disabled={bench || !snapshot.reportAvailable || saving}
        >
          {saving ? t("Saving…") : t("Save Diagnostic Report")}
        </button>
      </KeyRow>
      {bench ? <p className="button-hint">{t("Bench: nothing is saved.")}</p> : null}
      {!adapterReady ? (
        <p className="button-hint">{t("Connect and verify MongoosePro JLR to enable the read.")}</p>
      ) : null}
    </section>
  );
}
