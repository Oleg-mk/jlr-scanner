import { SwapLabel } from "./StableLabel";
import { useReadOpen } from "../useReadOpen";
import { parameterNote, passportLabel, t, useLanguage } from "../i18n";
import { parameterName } from "../parameterNames";
import type { CatalogueComparison, ModulePassportSnapshot, PassportReading } from "../passport";
import { StatusBadge } from "./StatusBadge";
import { refusalText } from "../refusals";

interface PassportPanelProps {
  snapshot: ModulePassportSnapshot;
  running: boolean;
  adapterReady: boolean;
  surveyed: boolean;
  /** On the bench (ADR-0020): every reading is synthetic. */
  bench?: boolean;
  /** How many times the person has asked to see the list, from the window that says it is read. */
  shown?: number;
}

function badge(snapshot: ModulePassportSnapshot, running: boolean, bench: boolean) {
  if (running) return <StatusBadge tone="pending">{t("Reading…")}</StatusBadge>;
  if (snapshot.state === "FINISHED") {
    return bench ? (
      <StatusBadge tone="pending">{t("SYNTHETIC")}</StatusBadge>
    ) : (
      <StatusBadge tone="positive">{t("Read")}</StatusBadge>
    );
  }
  return <StatusBadge tone="neutral">{t("Not started")}</StatusBadge>;
}

/**
 * The label a reader sees for an identifier is this project's own wording
 * where it has one (ADR-0027, decision 5); SDD's name otherwise. SDD's name
 * stays underneath either way, because it is the row's identity in the report.
 */
function label(row: PassportReading): string {
  return passportLabel(row.identifier) ?? parameterName(row.parameter, row.parameterTexts);
}

/**
 * What the catalogue says about one number (ADR-0033). Four states, none of
 * them a verdict: the word *outdated* appears nowhere, because the data
 * cannot support it.
 */
function catalogue(comparison: CatalogueComparison | null) {
  if (comparison === null) return <span className="module-validation">—</span>;
  switch (comparison.state) {
    case "AGREES":
      return (
        <span className="catalogue catalogue--agrees">
          {t("the same number")}
          {comparison.partType !== null ? (
            <span className="module-validation"> {comparison.partType}</span>
          ) : null}
        </span>
      );
    case "DIFFERS":
      return (
        <span className="catalogue catalogue--differs">
          {t("the catalogue names")} <code>{comparison.expected}</code>
          {comparison.partType !== null ? (
            <span className="module-validation"> {comparison.partType}</span>
          ) : null}
        </span>
      );
    case "NOT_NAMED":
      return <span className="module-validation">{t("the catalogue names no part here")}</span>;
    default:
      return (
        <span className="module-validation">
          {t("the catalogue does not carry this assembly")}
        </span>
      );
  }
}

/** The date the catalogue carries, as the readings report it. */
function dated(snapshot: ModulePassportSnapshot): string | null {
  for (const row of snapshot.readings) {
    if (row.catalogue?.dated) return row.catalogue.dated;
  }
  return null;
}

export function PassportPanel({
  snapshot,
  running,
  adapterReady,
  surveyed,
  bench = false,
  shown = 0,
}: PassportPanelProps) {
  useLanguage();
  const families = Array.from(new Set(snapshot.readings.map((row) => row.ecuFamily)));
  const silent = snapshot.silent ?? [];
  /*
   * A passport read of a whole car is a table per module and dozens of rows
   * in each: worth having, and not worth having on screen at all times. It
   * waits, closed, until somebody asks for it (2026-12-20).
   */
  const [open, setOpen] = useReadOpen(snapshot.readings.length, shown);

  return (
    <section className="passport-panel" aria-labelledby="passport-title">
      <div className="section-heading section-heading--action section-heading--pinned">
        <div>
          <p className="eyebrow">{t("Module passport")}</p>
          <h2 id="passport-title">{t("What every module says it is")}</h2>
        </div>
        {families.length > 0 ? (
          <button
            className="button button--quiet"
            type="button"
            aria-expanded={open}
            onClick={() => setOpen((shown) => !shown)}
          >
            <SwapLabel
              on={open}
              whenOn={t("Put the passports away")}
              whenOff={t("Show the passports of {modules} module(s)", { modules: families.length })}
            />
          </button>
        ) : null}
        {badge(snapshot, running, bench)}
      </div>
      <p className="operation-copy">
        {t(
          "The part numbers fitted, the serial, the software and hardware levels — read from the identifiers the data declares for each module, once each. The text is shown as the module holds it. Where the loaded data carries JLR's own part lineage, each number is set against it. Read-only; nothing is written anywhere.",
        )}
      </p>

      {snapshot.state !== "IDLE" ? (
        <p className="button-hint" role="status">
          {t("{asked} of {planned} identifier reads over {modules} modules, {answered} answered", {
            asked: snapshot.asked,
            planned: snapshot.planned,
            modules: snapshot.modules,
            answered: snapshot.answered,
          })}
        </p>
      ) : null}
      {silent.length > 0 ? (
        <p className="button-hint">
          {t("Kept silent, and so were not asked for the rest: {modules}.", { modules: silent.join(", ") })}{" "}
          {t("To ask them again, check the modules again.")}
        </p>
      ) : null}
      {!adapterReady ? (
        <p className="button-hint">{t("Connect and verify the adapter, or the bench, first.")}</p>
      ) : !surveyed ? (
        <p className="button-hint">{t("Survey the vehicle first: the modules to ask come from it.")}</p>
      ) : null}
      {snapshot.error !== null ? (
        <div className="error-banner" role="alert">
          <h3>{t(snapshot.error.message)}</h3>
          {snapshot.error.technicalDetails !== null ? (
            <details className="technical-details">
              <summary>{t("Technical details")}</summary>
              <code>{snapshot.error.technicalDetails}</code>
            </details>
          ) : null}
        </div>
      ) : null}

      <div className="rows">
      {open
        ? families.map((family) => (
        <div key={family} className="passport-module">
          <h3 className="passport-subtitle rows__name">{family}</h3>
          <table className="module-table">
            <thead>
              <tr>
                <th scope="col">{t("What")}</th>
                <th scope="col">{t("Address")}</th>
                <th scope="col">{t("The module holds")}</th>
                <th scope="col">{t("JLR's catalogue")}</th>
              </tr>
            </thead>
            <tbody>
              {snapshot.readings
                .filter((row) => row.ecuFamily === family)
                .map((row) => (
                  <tr key={`${row.ecuFamily}-${row.identifier}-${row.parameter}`}>
                    <td>
                      <strong>{label(row)}</strong>
                      <div className="module-validation">{row.parameter}</div>
                    </td>
                    <td>
                      <code>{row.identifier}</code>
                    </td>
                    <td>
                      {row.reason !== null ? (
                        <span className="module-validation">{t("no answer")}</span>
                      ) : row.negativeResponse !== null ? (
                        <span className="module-validation">
                          {t("the module declined: {code}", { code: refusalText(row.negativeResponse) })}
                        </span>
                      ) : row.value !== null ? (
                        <code className="passport-value">{row.value}</code>
                      ) : (
                        "—"
                      )}
                      {row.note !== null ? (
                        <div className="module-validation">{parameterNote(row.note)}</div>
                      ) : null}
                    </td>
                    <td>{catalogue(row.catalogue)}</td>
                  </tr>
                ))}
            </tbody>
          </table>
        </div>
          ))
        : null}
      </div>

      {snapshot.readings.length > 0 ? (
        <p className="button-hint passport-caveat">
          {t(
            "These are the texts the modules hold, as they hold them. The last column is JLR's own part lineage as SDD carries it, dated {dated}: a number that differs from it is a difference and not a fault — a replaced unit, another market, a later update all produce one. This product compares numbers and changes nothing.",
            { dated: dated(snapshot) ?? t("unknown") },
          )}
        </p>
      ) : null}
    </section>
  );
}
