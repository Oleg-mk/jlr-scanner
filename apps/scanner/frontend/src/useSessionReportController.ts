import { useCallback, useEffect, useRef, useState } from "react";
import { flushSync } from "react-dom";
import { t } from "./i18n";
import {
  REPORT_STYLES,
  buildReport,
  revealInFolder,
  saveReportHtml,
  type PrintableReport,
  type SessionBundle,
} from "./printableReport";
import {
  createSessionReportSnapshot,
  saveSessionReportFile,
  type SessionReportClient,
  type SessionReportSnapshot,
} from "./sessionReport";

/** How often the session's own copy is written while a check is running. */
export const AUTOSAVE_DURING_CHECK_MS = 10_000;

/** A copy that could not be written is tried again this long after (2026-12-22). */
export const AUTOSAVE_RETRY_MS = 10_000;

/**
 * @param checking A check of every module is running: it records an answer
 * every second or so, and the copy, which holds the whole session, is written
 * every ten seconds and once more the moment the check ends.
 */
export function useSessionReportController(client: SessionReportClient, checking = false) {
  const [snapshot, setSnapshot] = useState<SessionReportSnapshot>(createSessionReportSnapshot);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // The bench (ADR-0020): the report is read for the screen, never for a file.
  const [preview, setPreview] = useState<string | null>(null);
  // The readable report (ADR-0031), once built, and whether the VIN and the
  // adapter's serial are masked in it.
  const [document, setDocument] = useState<PrintableReport | null>(null);
  const [mask, setMask] = useState(false);
  const [savedPath, setSavedPath] = useState<string | null>(null);
  // Where the shell keeps the session's own copy, written after every
  // recorded operation (2026-12-03); null until the first record, and
  // again after a new session empties the report.
  const [autosavedPath, setAutosavedPath] = useState<string | null>(null);
  // What the copy held when it was last written, and when that was.
  const lastCopy = useRef<{ records: number; atMs: number } | null>(null);
  // A copy that could not be written: tried again, and what it said cleared once one is.
  const autosaveFailed = useRef(false);
  const [retry, setRetry] = useState(0);

  const refresh = useCallback(async () => {
    try {
      setSnapshot(await client.getState());
    } catch {
      // A missing state leaves the last known counts; the save path reports its own error.
    }
  }, [client]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  // One write per change of what the session holds: the counts are the
  // signal, so a refresh that found nothing new writes nothing.
  const recordCount =
    snapshot.captures +
    snapshot.moduleReads +
    snapshot.calibrationReads +
    snapshot.standardObdReads +
    snapshot.liveReadRuns +
    snapshot.mileageSurveys +
    snapshot.modulePassports +
    snapshot.ccfReads +
    snapshot.batteryReads +
    snapshot.dtcClears +
    snapshot.routineRuns +
    snapshot.subNetworkReads;
  useEffect(() => {
    if (!snapshot.reportAvailable) {
      lastCopy.current = null;
      setAutosavedPath(null);
      return;
    }
    if (snapshot.mode !== "real" || client.autosave === undefined) return;
    if (lastCopy.current?.records === recordCount) return;
    const autosave = client.autosave.bind(client);
    const write = () => {
      const copy = { records: recordCount, atMs: Date.now() };
      lastCopy.current = copy;
      // A copy overtaken by the next record still says where it is kept; one
      // of a session that is over does not.
      const ofThisSession = () => lastCopy.current !== null && lastCopy.current.atMs >= copy.atMs;
      void autosave()
        .then((path) => {
          if (!ofThisSession()) return;
          setAutosavedPath(path);
          // Written after a write that failed: what that one said is over.
          if (autosaveFailed.current) {
            autosaveFailed.current = false;
            setError(null);
          }
        })
        .catch((caught: unknown) => {
          if (!ofThisSession()) return;
          setError(caught instanceof Error ? caught.message : String(caught));
          autosaveFailed.current = true;
          // Not written, so not counted as written: it is tried again in a while.
          if (lastCopy.current === copy) lastCopy.current = { records: -1, atMs: copy.atMs };
          window.setTimeout(() => setRetry((count) => count + 1), AUTOSAVE_RETRY_MS);
        });
    };
    const last = lastCopy.current;
    const wait = checking && last !== null ? last.atMs + AUTOSAVE_DURING_CHECK_MS - Date.now() : 0;
    if (wait <= 0) {
      write();
      return;
    }
    const timer = window.setTimeout(write, wait);
    return () => window.clearTimeout(timer);
  }, [checking, client, recordCount, retry, snapshot.mode, snapshot.reportAvailable]);

  const save = useCallback(async () => {
    setSaving(true);
    setError(null);
    try {
      await saveSessionReportFile(await client.getReportJson());
    } catch (caught) {
      setError(caught instanceof Error ? caught.message : String(caught));
    } finally {
      setSaving(false);
    }
  }, [client]);

  const showPreview = useCallback(async () => {
    setError(null);
    try {
      setPreview(await client.getReportJson());
    } catch (caught) {
      setError(caught instanceof Error ? caught.message : String(caught));
    }
  }, [client]);

  const hidePreview = useCallback(() => setPreview(null), []);

  /**
   * The readable report (ADR-0031): the same session as a document. Built
   * on demand from the bundle, in the interface's language, with the VIN
   * and the adapter's serial masked when the tester asks. It is in the page
   * when this resolves: printing and saving take it from there, and before
   * 2026-12-19 both looked before it was drawn, so that the first print was
   * an empty page and the first save wrote nothing.
   */
  const buildDocument = useCallback(
    async (masked: boolean): Promise<PrintableReport | null> => {
      setError(null);
      try {
        const bundle = JSON.parse(await client.getReportJson()) as SessionBundle;
        const built = buildReport(bundle, t, masked);
        flushSync(() => setDocument(built));
        return built;
      } catch (caught) {
        setError(caught instanceof Error ? caught.message : String(caught));
        return null;
      }
    },
    [client],
  );

  const showDocument = useCallback(async () => {
    await buildDocument(mask);
  }, [buildDocument, mask]);

  const hideDocument = useCallback(() => setDocument(null), []);

  const setMasked = useCallback(
    async (next: boolean) => {
      setMask(next);
      if (document !== null) await buildDocument(next);
    },
    [buildDocument, document],
  );

  /**
   * Print through the platform's own dialog, where a PDF writer is a printer.
   * The session as it is now: a document shown before the last reads is
   * built anew.
   */
  const print = useCallback(async () => {
    if ((await buildDocument(mask)) === null) return;
    // The document is in the page; the print stylesheet hides everything else.
    window.print();
  }, [buildDocument, mask]);

  /** Save the document as one web page, styles and all. */
  const saveDocument = useCallback(async () => {
    if ((await buildDocument(mask)) === null) return;
    const node = window.document.getElementById("printable-report");
    if (node === null) return;
    const page = [
      "<!doctype html>",
      '<html><head><meta charset="utf-8">',
      `<title>${t("Diagnostic session report")}</title>`,
      // The page's own styles travel in its head; in the application they
      // come from the stylesheet, since its policy allows no inline style.
      `<style>${REPORT_STYLES}</style>`,
      "</head><body>",
      node.outerHTML,
      "</body></html>",
    ].join("");
    try {
      setSavedPath(await saveReportHtml(page, Date.now()));
    } catch (caught) {
      setError(caught instanceof Error ? caught.message : String(caught));
    }
  }, [buildDocument, mask]);

  const reveal = useCallback(async () => {
    if (savedPath === null) return;
    try {
      await revealInFolder(savedPath);
    } catch (caught) {
      setError(caught instanceof Error ? caught.message : String(caught));
    }
  }, [savedPath]);

  const revealAutosaved = useCallback(async () => {
    if (autosavedPath === null) return;
    try {
      await revealInFolder(autosavedPath);
    } catch (caught) {
      setError(caught instanceof Error ? caught.message : String(caught));
    }
  }, [autosavedPath]);

  return {
    snapshot,
    saving,
    error,
    preview,
    refresh,
    save,
    showPreview,
    hidePreview,
    document,
    mask,
    setMasked,
    showDocument,
    hideDocument,
    print,
    saveDocument,
    savedPath,
    reveal,
    autosavedPath,
    revealAutosaved,
  };
}
