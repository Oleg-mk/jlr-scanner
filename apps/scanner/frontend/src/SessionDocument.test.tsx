import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ReportPanel } from "./components/ReportPanel";
import {
  createSessionReportSnapshot,
  type SessionReportClient,
  type SessionReportSnapshot,
} from "./sessionReport";
import { useSessionReportController } from "./useSessionReportController";

/**
 * The document is taken from the page: the print dialog prints what is drawn,
 * and the saved web page is the drawn element. A tester's first "Print" gave
 * an empty sheet and his first "Save" nothing at all (2026-12-18), because
 * both looked before the document had been drawn.
 */
const READY: SessionReportSnapshot = {
  ...createSessionReportSnapshot(),
  mode: "real",
  moduleReads: 1,
  reportAvailable: true,
};

function session(...answers: string[]) {
  const given = [...answers];
  const client: SessionReportClient = {
    getState: () => Promise.resolve(READY),
    getReportJson: () =>
      Promise.resolve(
        JSON.stringify({
          session_mode: "real",
          module_reads: [
            {
              ecuFamily: "IPC",
              operation: "Read fault codes",
              decodedResult: given.length > 1 ? given.shift() : given[0],
            },
          ],
        }),
      ),
  };
  function Panel() {
    const report = useSessionReportController(client);
    return (
      <ReportPanel
        snapshot={report.snapshot}
        error={report.error}
        saving={report.saving}
        onSave={() => {}}
        document={report.document}
        mask={report.mask}
        onMaskChange={(masked) => void report.setMasked(masked)}
        onShowDocument={() => void report.showDocument()}
        onHideDocument={report.hideDocument}
        onPrint={() => void report.print()}
        onSaveDocument={() => void report.saveDocument()}
        savedPath={report.savedPath}
      />
    );
  }
  return Panel;
}

/** Press a button once, and let what it started come to its end. */
async function press(name: string) {
  const button = await screen.findByRole("button", { name });
  await act(async () => {
    fireEvent.click(button);
    await Promise.resolve();
  });
}

describe("the document, printed and saved", () => {
  beforeEach(() => {
    URL.createObjectURL = vi.fn(() => "blob:report");
    URL.revokeObjectURL = vi.fn();
  });
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("is in the page when the first print opens its dialog", async () => {
    const printed: string[] = [];
    window.print = vi.fn(() => {
      printed.push(document.getElementById("printable-report")?.textContent ?? "an empty page");
    });
    const Panel = session("U0121-00");
    render(<Panel />);
    await press("Print / save as PDF");
    await waitFor(() => expect(printed).toHaveLength(1));
    expect(printed[0]).toContain("U0121-00");
  });

  it("is written by the first save, and not only by the second", async () => {
    const pages: Blob[] = [];
    URL.createObjectURL = vi.fn((page: Blob | MediaSource) => {
      pages.push(page as Blob);
      return "blob:report";
    });
    vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(() => {});
    const Panel = session("U0121-00");
    render(<Panel />);
    await press("Save as a web page");
    // One press; the file is made when the window has said where it goes, and
    // on a busy machine that is later than the press.
    await waitFor(() => expect(pages).toHaveLength(1));
    expect(await screen.findByText(/Document written to prowlone-report-/)).toBeVisible();
  });

  it("is the session as it is now, not as it was when the document was first shown", async () => {
    const printed: string[] = [];
    window.print = vi.fn(() => {
      printed.push(document.getElementById("printable-report")?.textContent ?? "an empty page");
    });
    const Panel = session("U0121-00", "no fault codes");
    render(<Panel />);
    await press("Prepare the document");
    expect(await screen.findByText("U0121-00")).toBeVisible();
    await press("Print / save as PDF");
    await waitFor(() => expect(printed).toEqual([expect.stringContaining("no fault codes")]));
    expect(printed[0]).not.toContain("U0121-00");
  });
});
