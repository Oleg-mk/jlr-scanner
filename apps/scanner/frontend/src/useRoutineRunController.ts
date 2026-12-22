import { useCallback, useEffect, useRef, useState } from "react";
import type { VehicleDescription } from "./library";
import {
  createRoutineRunSnapshot,
  type RoutineRunClient,
  type RoutineRunSnapshot,
} from "./routineRun";

function failed(error: unknown): RoutineRunSnapshot {
  return {
    ...createRoutineRunSnapshot(),
    state: "FAILED",
    error: {
      category: "INTERNAL_FAILURE",
      message: error instanceof Error ? error.message : String(error),
      technicalDetails: null,
      stage: "PREPARATION",
    },
  };
}

/**
 * A routine run as the interface sees it (ADR-0036, step 2): the start is
 * one request, then the shell moves the run by itself (`run_driver`) - a
 * keep-alive or the request for results, by its clock and the data's
 * time - and this looks every second until the shell says the run has ended. A stop is one
 * request too, and gets through between two steps. The confirmation is the
 * caller's, before the start.
 */
export function useRoutineRunController(
  client: RoutineRunClient,
  vehicle: VehicleDescription,
  serviceMode: boolean,
  onEnded: () => void | Promise<void>,
  stepIntervalMs = 1000,
) {
  const [snapshot, setSnapshot] = useState<RoutineRunSnapshot>(createRoutineRunSnapshot);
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
    let live = true;
    void client
      .getState()
      .then((next) => {
        if (live) setSnapshot(next);
      })
      .catch(() => {
        // No state yet is the idle state.
      });
    return () => {
      live = false;
      clearTimer();
    };
  }, [client, clearTimer]);

  // `link` is the link of the read the person saw: the core starts nothing once the cable is on
  // another (the re-audit of 2026-12-22).
  const start = useCallback(
    async (ecuFamily: string, testId: string, routine: string | null, link: number) => {
      if (!serviceMode) return;
      setBusy(true);
      clearTimer();
      try {
        const started = await client.start({ ecuFamily, testId, routine, context: vehicle, link });
        setSnapshot(started);
        if (started.state !== "RUNNING") {
          await onEnded();
          return;
        }
        timer.current = setInterval(() => {
          // One step at a time: a slow answer must not pile requests up.
          if (stepping.current) return;
          stepping.current = true;
          void client
            .step()
            .then((next) => {
              setSnapshot(next);
              if (next.state !== "RUNNING") {
                clearTimer();
                void onEnded();
              }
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
    },
    [clearTimer, client, onEnded, serviceMode, stepIntervalMs, vehicle],
  );

  const stop = useCallback(async () => {
    clearTimer();
    try {
      setSnapshot(await client.stop());
      await onEnded();
    } catch (error) {
      setSnapshot(failed(error));
    }
  }, [clearTimer, client, onEnded]);

  /** Another car: what a run came to on the last one is not about it. */
  const forget = useCallback(() => {
    setSnapshot((current) => (current.state === "RUNNING" ? current : createRoutineRunSnapshot()));
  }, []);

  return {
    snapshot,
    running: snapshot.state === "RUNNING",
    busy,
    start,
    stop,
    forget,
  };
}
