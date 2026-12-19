import { t, useLanguage } from "../i18n";

/**
 * What stands where an answer would, when the module gave none: not an error,
 * and no advice to look at the cable, which carried the request. Before
 * 2026-12-19 it said "Failed" and sent the reader to the adapter.
 */
export function Unanswered({ details }: { details: string | null }) {
  useLanguage();
  return (
    <div role="status">
      <p className="button-hint">
        {t(
          "The module did not answer this request. When a module does not have what is asked, it stays silent, so this alone is not a fault of the car or of the cable. If other requests go unanswered too, check that the ignition is on.",
        )}
      </p>
      {details === null ? null : (
        <details>
          <summary>{t("Technical details")}</summary>
          <code>{details}</code>
        </details>
      )}
    </div>
  );
}
