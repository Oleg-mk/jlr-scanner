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

/** What a check that was let go to its end came to. */
export interface CheckEnd {
  asked: number;
  /** The modules that gave their codes, or said they hold none. */
  answered: number;
  /** The modules that answered with a refusal: they gave no codes (2026-12-22). */
  refused: number;
  /** The codes, and how many modules hold them. */
  codes: number;
  withCodes: number;
  /** How far it got before the cable was gone, where that ended it. */
  cableLost: { done: number; total: number } | null;
}

/**
 * SDD's network integrity test, read-only: one confirmed-fault-code request
 * to each module in turn, each answer handed back as it arrives. Stopping
 * finishes the module in flight and goes no further.
 *
 * A bus on which every module stayed silent is listened to for a few
 * seconds at the end, so the session's file says by itself whether there is
 * traffic on that pair of pins. Listening transmits nothing.
 *
 * A cable that is gone ends the check: every module after it would fail the
 * same way, and none of it would be about the car (the first tester's
 * F-Type, 2026-12-15: 31 failures, and the panel said connected).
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
  // How far the last check got before the cable was gone.
  const [cableLost, setCableLost] = useState<{ done: number; total: number } | null>(null);
  const stopRequested = useRef(false);

  const run = useCallback(
    async (modules: ModuleSurveyEntry[]): Promise<CheckEnd | null> => {
      if (modules.length === 0) return null;
      stopRequested.current = false;
      let lost: CheckEnd["cableLost"] = null;
      setSilent([]);
      setCableLost(null);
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
        if (snapshot.error?.category === "ADAPTER_NOT_FOUND") {
          lost = { done: index, total: modules.length };
          setCableLost(lost);
          stopRequested.current = true;
          break;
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
      // Stopped by the person: they know.
      if (stopRequested.current && lost === null) return null;
      const answered = asked.filter(({ snapshot }) => snapshot.state === "SUCCEEDED" && snapshot.negativeResponse === null);
      const refused = asked.filter(({ snapshot }) => snapshot.state === "SUCCEEDED" && snapshot.negativeResponse !== null);
      const withCodes = answered.filter(({ snapshot }) => snapshot.dtcs.length > 0);
      return {
        asked: asked.length,
        answered: answered.length,
        refused: refused.length,
        codes: withCodes.reduce((total, { snapshot }) => total + snapshot.dtcs.length, 0),
        withCodes: withCodes.length,
        cableLost: lost,
      };
    },
    [captureClient, client, onResult, vehicle],
  );

  /** Another car: what the last check said of its buses is not about it. */
  const forget = useCallback(() => {
    setSilent([]);
    setCableLost(null);
  }, []);

  const stop = useCallback(() => {
    stopRequested.current = true;
  }, []);

  return {
    progress,
    current,
    includeHypothesis,
    setIncludeHypothesis,
    silent,
    cableLost,
    run,
    stop,
    forget,
  };
}
