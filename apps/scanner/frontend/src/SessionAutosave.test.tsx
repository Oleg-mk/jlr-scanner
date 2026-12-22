import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  createSessionReportSnapshot,
  type SessionReportClient,
  type SessionReportSnapshot,
} from "./sessionReport";
import { AUTOSAVE_DURING_CHECK_MS, AUTOSAVE_RETRY_MS, useSessionReportController } from "./useSessionReportController";

/**
 * The session's own copy (2026-12-03) holds the whole session and is written
 * after every recorded operation. A check records an answer every second or
 * so, and on an old laptop writing the whole of it after each one is work the
 * check waits behind: while one runs the copy is written every ten seconds,
 * and once more the moment it ends.
 */
const PATH = "C:/Users/you/Downloads/ProwlOne/prowlone-session-1.json";

function session() {
  let state: SessionReportSnapshot = { ...createSessionReportSnapshot(), mode: "real" };
  const autosave = vi.fn(() => Promise.resolve<string | null>(PATH));
  const client: SessionReportClient = {
    getState: () => Promise.resolve(state),
    getReportJson: () => Promise.resolve("{}"),
    autosave,
  };
  const { result, rerender } = renderHook(
    ({ checking }: { checking: boolean }) => useSessionReportController(client, checking),
    { initialProps: { checking: false } },
  );
  const reads = async (moduleReads: number) => {
    state = { ...state, moduleReads, reportAvailable: moduleReads > 0 };
    await act(() => result.current.refresh());
  };
  return {
    autosave,
    result,
    reads,
    check: async (checking: boolean) => {
      await act(async () => rerender({ checking }));
    },
  };
}

describe("the session's own copy", () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  it("is tried again when a write failed, and what the failure said goes once one is written (2026-12-22)", async () => {
    const { autosave, reads, result } = session();
    autosave.mockImplementationOnce(() => Promise.reject(new Error("the disk is full")));
    await reads(1);
    expect(autosave).toHaveBeenCalledTimes(1);
    expect(result.current.error).toBe("the disk is full");
    await act(() => vi.advanceTimersByTimeAsync(AUTOSAVE_RETRY_MS));
    expect(autosave).toHaveBeenCalledTimes(2);
    expect(result.current.autosavedPath).toBe(PATH);
    expect(result.current.error).toBeNull();
  });

  it("is written after every record while no check runs", async () => {
    const { autosave, reads, result } = session();
    await reads(1);
    await reads(2);
    expect(autosave).toHaveBeenCalledTimes(2);
    expect(result.current.autosavedPath).toBe(PATH);
    // Nothing new, nothing written.
    await reads(2);
    expect(autosave).toHaveBeenCalledTimes(2);
  });

  it("is written every ten seconds during a check, and once more when it ends", async () => {
    const { autosave, check, reads } = session();
    await check(true);
    await reads(1);
    expect(autosave).toHaveBeenCalledTimes(1);

    // A block a second: none of them is a write of its own.
    for (let block = 2; block <= 9; block += 1) {
      await act(() => vi.advanceTimersByTimeAsync(1_000));
      await reads(block);
    }
    expect(autosave).toHaveBeenCalledTimes(1);
    await act(() => vi.advanceTimersByTimeAsync(AUTOSAVE_DURING_CHECK_MS - 8_000));
    expect(autosave).toHaveBeenCalledTimes(2);

    await reads(10);
    expect(autosave).toHaveBeenCalledTimes(2);
    await check(false);
    expect(autosave).toHaveBeenCalledTimes(3);
    // The last answer, counted after the check ended, is not left out.
    await reads(11);
    expect(autosave).toHaveBeenCalledTimes(4);
  });

  it("belongs to its session: a new one begins with no copy", async () => {
    const { autosave, reads, result } = session();
    await reads(1);
    await reads(0);
    expect(result.current.autosavedPath).toBeNull();
    await reads(1);
    expect(autosave).toHaveBeenCalledTimes(2);
    expect(result.current.autosavedPath).toBe(PATH);
  });
});
