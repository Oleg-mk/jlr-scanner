import { useEffect, useState } from "react";
import { t, useLanguage } from "../i18n";
import type { LibraryIssue } from "../library";
import type { LibrarySnapshot } from "../library";
import { StatusBadge } from "./StatusBadge";

/** Days before the date at which the panel starts asking for a new copy. */
const RENEWAL_NOTICE_DAYS = 7;

/**
 * What the stamp on the copy says (ADR-0019). Under MATCHES the library
 * loaded and the copy is named; under every other value the application
 * refused the copy, and the notice says why and what to do.
 */
function issueNotice(issue: LibraryIssue) {
  const values = {
    name: issue.issuedTo,
    date: issue.issuedOn,
    code: issue.issueCode,
    until: issue.validUntil,
    days: issue.daysLeft,
  };
  switch (issue.integrity) {
    case "MATCHES":
      return (
        <>
          <p className="library-issue">
            {t(
              "Issued to {name} on {date}, copy {code}, valid until {until} ({days} days left). This copy is personal; every report carries it.",
              values,
            )}
          </p>
          {issue.daysLeft <= RENEWAL_NOTICE_DAYS ? (
            <p className="library-issue library-issue--warning" role="status">
              {t("This copy expires in {days} days; ask for a new one before then.", values)}
            </p>
          ) : null}
        </>
      );
    case "EXPIRED":
      return (
        <p className="library-issue library-issue--warning" role="alert">
          {t(
            "This copy, issued to {name} until {until}, has expired. The library was not loaded; ask for a new copy.",
            values,
          )}
        </p>
      );
    case "NO_STAMP":
      return (
        <p className="library-issue library-issue--warning" role="alert">
          {t(
            "This library carries no issue stamp. The application loads only a copy issued to a named person; ask for one.",
          )}
        </p>
      );
    case "UNSIGNED":
      return (
        <p className="library-issue library-issue--warning" role="alert">
          {t("The stamp of this copy is not signed. The library was not loaded; ask for a new copy.")}
        </p>
      );
    case "BAD_SIGNATURE":
      return (
        <p className="library-issue library-issue--warning" role="alert">
          {t("The stamp's signature is not the owner's. The library was not loaded; ask for a new copy.")}
        </p>
      );
    case "MISMATCH":
      return (
        <p className="library-issue library-issue--warning" role="alert">
          {t(
            "The data does not match its stamp: issued to {name}, copy {code}. The library was not loaded; ask for a new copy.",
            values,
          )}
        </p>
      );
    case "STAMP_REMOVED":
      return (
        <p className="library-issue library-issue--warning" role="alert">
          {t(
            "The stamp file is missing; the data carries copy {code}. The library was not loaded; ask for a new copy.",
            values,
          )}
        </p>
      );
    default:
      return null;
  }
}

interface LibraryPanelProps {
  snapshot: LibrarySnapshot;
  directory: string;
  busy: boolean;
  /**
   * The library remembered from last time is being read on start. It shows the
   * same count of seconds as any other reading, but it takes nothing away:
   * another one can be chosen and loaded over it while it runs.
   */
  restoring?: boolean;
  onDirectoryChange: (directory: string) => void;
  /** Present when the shell can open a native dialog; what is chosen there is opened at once. */
  onChooseLibrary?: () => void;
  onLoad: () => void;
}

function badge(snapshot: LibrarySnapshot) {
  switch (snapshot.state) {
    case "LOADED":
      return <StatusBadge tone="positive">{t("Loaded")}</StatusBadge>;
    case "PARTIALLY_LOADED":
      return <StatusBadge tone="pending">{t("Partially loaded")}</StatusBadge>;
    case "FAILED":
      return <StatusBadge tone="negative">{t("Failed")}</StatusBadge>;
    default:
      return <StatusBadge tone="neutral">{t("Built-in data only")}</StatusBadge>;
  }
}

export function LibraryPanel({
  snapshot,
  directory,
  busy,
  restoring = false,
  onDirectoryChange,
  onChooseLibrary,
  onLoad,
}: LibraryPanelProps) {
  useLanguage();
  // Seconds since the load began. A disabled button is not enough on a slow
  // machine: the owner's 2016 Mac read a 177 MB library with nothing moving
  // on screen, and he took it for a hang (2026-09-10).
  const reading = busy || restoring;
  // A copy that was refused says why in the notice below, in the language of
  // the window; its message is the same sentence in English.
  const refused =
    snapshot.state === "FAILED" && snapshot.issue !== null && snapshot.issue.integrity !== "MATCHES";
  const loaded = snapshot.state === "LOADED" || snapshot.state === "PARTIALLY_LOADED";
  // A library chosen in the computer's own window is opened at once. Only a
  // path written into the field by hand needs a key of its own.
  const [typed, setTyped] = useState(false);
  const [elapsed, setElapsed] = useState(0);
  useEffect(() => {
    if (!reading) {
      setElapsed(0);
      return;
    }
    const started = Date.now();
    setElapsed(0);
    const timer = window.setInterval(
      () => setElapsed(Math.round((Date.now() - started) / 1000)),
      1000,
    );
    return () => window.clearInterval(timer);
  }, [reading]);
  return (
    <section className="library-panel" aria-labelledby="library-title">
      <div className="section-heading section-heading--action">
        <div>
          <p className="eyebrow">{t("Diagnostic data")}</p>
          <h2 id="library-title">{t("Data library")}</h2>
        </div>
        {badge(snapshot)}
      </div>

      <p className="operation-copy">
        {t(
          "What ProwlOne knows of each car is in your library. Choose the archive as it was sent to you, without unpacking it, and leave it where it is: it is read from there at every start.",
        )}
      </p>

      <div className="field-row">
        <label className="field field--wide">
          <span>{t("Library: the archive or its folder")}</span>
          <input
            type="text"
            name="libraryDirectory"
            value={directory}
            placeholder="C:\Users\you\Downloads\prowlone-library.zip"
            onChange={(event) => {
              setTyped(true);
              onDirectoryChange(event.target.value);
            }}
          />
        </label>
        {onChooseLibrary ? (
          <button
            className={`button ${loaded ? "button--secondary" : "button--primary"}`}
            type="button"
            onClick={() => {
              setTyped(false);
              onChooseLibrary();
            }}
            disabled={busy}
            title={restoring ? t("Another library can be chosen while this one is read.") : undefined}
          >
            {t("Choose library…")}
          </button>
        ) : null}
        {typed || onChooseLibrary === undefined ? (
          <button
            className="button button--secondary"
            type="button"
            onClick={onLoad}
            disabled={busy || directory.trim() === ""}
          >
            {busy ? t("Working…") : t("Load library")}
          </button>
        ) : null}
      </div>

      {reading ? (
        <p className="library-status" role="status">
          {restoring ? t("Reading the library remembered from last time…") : t("Reading the library…")}{" "}
          {elapsed}&nbsp;{t("sec")}
          <br />
          <span className="button-hint">
            {restoring
              ? t(
                  "Another library can be chosen right now; the newer one wins and this reading is dropped.",
                )
              : t(
                  "A large library takes seconds on a fast machine and tens of seconds on an old one. Nothing is wrong; wait for the count to stop.",
                )}
          </span>
        </p>
      ) : refused ? null : (
        <p className="library-status" role="status">
          {t(snapshot.message)}
        </p>
      )}
      {snapshot.issue !== null ? issueNotice(snapshot.issue) : null}
      {snapshot.failures.length > 0 ? (
        <ul className="library-failures">
          {snapshot.failures.map((failure) => (
            <li key={failure.file}>
              <code>{failure.file}</code>: {failure.message}
            </li>
          ))}
        </ul>
      ) : null}
    </section>
  );
}
