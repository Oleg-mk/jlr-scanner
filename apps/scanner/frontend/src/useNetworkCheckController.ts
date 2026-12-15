import { useCallback, useRef, useState } from "react";
import { createCaptureSnapshot, type CaptureClient, type CaptureSnapshot } from "./capture";
import type { ModuleSurveyEntry, VehicleDescription } from "./library";
import { createModuleReadSnapshot, type ModuleReadClient, type ModuleReadSnapshot } from "./moduleRead";
import { SILENT_BUS_SECONDS, silentBuses, type SilentBusNotice } from "./silentBus";

function failedCheck(ecuFamily: string, error: unknown): ModuleReadSnapshot {
  return {
    ...createModuleReadSnapshot(),
    state: "FAILED",
    ecuFamily,
    error: {
      category: "INTERNAL_FAILURE",
      message: "Module read failed",
      technicalDetails: error instanceof Error ? error.message : String(error),
      stage: "FRONTEND_COMMAND",
    },
  };
}

/**
 * SDD's network integrity test, read-only: one confirmed-fault-code request
 * to each module in turn, each answer handed back as it arrives. Stopping
 * finishes the module in flight and goes no further.
 *
 * A bus on which every module stayed silent is listened to for a few
 * seconds at the end, so the session's file says by itself whether there is
 * traffic on that pair of pins. Listening transmits nothing.
 */
export function useNetworkCheckController(
  client: ModuleReadClient,
  captureClient: CaptureClient,
  vehicle: VehicleDescription,
  onResult: (snapshot: ModuleReadSnapshot) => void,
) {
  const [progress, setProgress] = useState<{ done: number; total: number } | null>(null);
  const [current, setCurrent] = useState<string | null>(null);
  const [includeHypothesis, setIncludeHypothesis] = useState(true);
  const [silent, setSilent] = useState<SilentBusNotice[]>([]);
  const stopRequested = useRef(false);

  const run = useCallback(
    async (modules: ModuleSurveyEntry[]) => {
      if (modules.length === 0) return;
      stopRequested.current = false;
      setSilent([]);
      const asked: { module: ModuleSurveyEntry; snapshot: ModuleReadSnapshot }[] = [];
      setProgress({ done: 0, total: modules.length });
      for (const [index, module] of modules.entries()) {
        if (stopRequested.current) break;
        setCurrent(module.ecuFamily);
        let snapshot: ModuleReadSnapshot;
        try {
          snapshot = await client.read({
            ecuFamily: module.ecuFamily,
            kind: "FAULT_CODES",
            identifier: null,
            context: vehicle,
          });
        } catch (error) {
          snapshot = failedCheck(module.ecuFamily, error);
        }
        asked.push({ module, snapshot });
        onResult(snapshot);
        setProgress({ done: index + 1, total: modules.length });
      }
      setCurrent(null);
      if (!stopRequested.current) {
        const notices: SilentBusNotice[] = [];
        for (const bus of silentBuses(asked)) {
          let heard: CaptureSnapshot;
          try {
            heard = await captureClient.listen(bus.routeId, SILENT_BUS_SECONDS, vehicle);
          } catch (error) {
            heard = {
              ...createCaptureSnapshot(),
              state: "FAILED",
              routeId: bus.routeId,
              error: error instanceof Error ? error.message : String(error),
            };
          }
          notices.push({ ...bus, heard });
        }
        setSilent(notices);
      }
      setProgress(null);
    },
    [captureClient, client, onResult, vehicle],
  );

  /** Another car: what the last check said of its buses is not about it. */
  const forget = useCallback(() => setSilent([]), []);

  const stop = useCallback(() => {
    stopRequested.current = true;
  }, []);

  return { progress, current, includeHypothesis, setIncludeHypothesis, silent, run, stop, forget };
}
