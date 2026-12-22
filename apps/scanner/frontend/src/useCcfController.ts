import { useCallback, useEffect, useRef, useState } from "react";
import { createCcfSnapshot, type CcfClient, type CcfReadSnapshot } from "./ccf";
import type { VehicleDescription } from "./library";

/** How often the interface looks at the run; the shell moves it by itself (`run_driver`). */
const STEP_INTERVAL_MS = 40;

function failed(error: unknown): CcfReadSnapshot {
  return {
    ...createCcfSnapshot(),
    state: "FINISHED",
    error: {
      category: "INTERNAL_FAILURE",
      message: "Reading the configuration failed",
      technicalDetails: error instanceof Error ? error.message : String(error),
      stage: "FRONTEND_COMMAND",
    },
  };
}

/**
 * The run walks every block read the shell planned, one request at a time.
 * The shell owns the plan, the decoding and the pace; this looks at the run
 * and owns the stop, so what was read stays when the run is abandoned.
 */
export function useCcfController(
  client: CcfClient,
  vehicle: VehicleDescription,
  stepIntervalMs: number = STEP_INTERVAL_MS,
) {
  const [snapshot, setSnapshot] = useState<CcfReadSnapshot>(createCcfSnapshot);
  const [busy, setBusy] = useState(false);
  const timer = useRef<ReturnType<typeof setInterval> | null>(null);
  const stepping = useRef(false);

  const clearTimer = useCallback(() => {
    if (timer.current !== null) {
      clearInterval(timer.current);
      timer.current = null;
    }
  }, []);

  useEffect(() => {
    let active = true;
    void client
      .getState()
      .then((next) => {
        if (active) setSnapshot(next);
      })
      .catch((error: unknown) => {
        if (active) setSnapshot(failed(error));
      });
    return () => {
      active = false;
    };
  }, [client]);

  useEffect(() => clearTimer, [clearTimer]);

  const stop = useCallback(async () => {
    clearTimer();
    try {
      setSnapshot(await client.finish());
    } catch (error) {
      setSnapshot(failed(error));
    }
  }, [clearTimer, client]);

  const start = useCallback(async () => {
    setBusy(true);
    clearTimer();
    try {
      const started = await client.start(vehicle);
      setSnapshot(started);
      if (started.state !== "RUNNING") return;
      timer.current = setInterval(() => {
        if (stepping.current) return;
        stepping.current = true;
        void client
          .step()
          .then((next) => {
            setSnapshot(next);
            if (next.state !== "RUNNING") clearTimer();
          })
          .catch((error: unknown) => {
            setSnapshot(failed(error));
            clearTimer();
          })
          .finally(() => {
            stepping.current = false;
          });
      }, stepIntervalMs);
    } catch (error) {
      setSnapshot(failed(error));
    } finally {
      setBusy(false);
    }
  }, [clearTimer, client, stepIntervalMs, vehicle]);

  /**
   * The whole read, awaited: what the network check runs first, so that each
   * optional module's silence is read against the car's own configuration
   * (ADR-0046). It ends when the shell's run ends - finished, refused for a
   * car whose configuration is paged, or stopped from the button.
   */
  const runToEnd = useCallback(async (): Promise<CcfReadSnapshot> => {
    clearTimer();
    setBusy(true);
    try {
      let next = await client.start(vehicle);
      setSnapshot(next);
      while (next.state === "RUNNING") {
        await new Promise((resolve) => setTimeout(resolve, stepIntervalMs));
        next = await client.step();
        setSnapshot(next);
      }
      return next;
    } catch (error) {
      const result = failed(error);
      setSnapshot(result);
      return result;
    } finally {
      setBusy(false);
    }
  }, [clearTimer, client, stepIntervalMs, vehicle]);

  /**
   * The cable has left the car it read, or was connected anew (ADR-0036,
   * amended 2026-12-22): the configuration read of that car is not this
   * car's, and the next check reads the car in hand.
   */
  const forget = useCallback(() => {
    clearTimer();
    setSnapshot(createCcfSnapshot());
  }, [clearTimer]);

  return {
    snapshot,
    busy,
    running: snapshot.state === "RUNNING",
    start,
    runToEnd,
    stop,
    forget,
  };
}
