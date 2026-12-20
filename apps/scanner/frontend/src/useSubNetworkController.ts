import { useCallback, useEffect, useRef, useState } from "react";
import type { VehicleDescription } from "./library";
import type { ModuleReadSnapshot } from "./moduleRead";
import {
  createSubNetworkSnapshot,
  type SubNetworkClient,
  type SubNetworkModuleRead,
  type SubNetworkReadSnapshot,
} from "./subNetworkRead";

/** How often the interface looks at the run; the core moves it by itself. */
const LOOK_EVERY_MS = 300;

/**
 * The modules behind a gateway as they are read. The core owns the run; this
 * looks at it, hands every answer on as it arrives, and owns the stop.
 *
 * @param onRead A module that answered, or was asked and stayed silent: its
 * codes join the car's, as every other module's do.
 * @param onEnded The run is over and its record is in the session.
 */
export function useSubNetworkController(
  client: SubNetworkClient,
  vehicle: VehicleDescription,
  onRead: (read: ModuleReadSnapshot) => void,
  onEnded: () => void | Promise<void>,
  lookEveryMs: number = LOOK_EVERY_MS,
) {
  const [snapshot, setSnapshot] = useState<SubNetworkReadSnapshot>(createSubNetworkSnapshot);
  // What the answer shown of each module was read through, for as long as
  // the answer is shown: a later run of another network does not take it.
  const [rows, setRows] = useState<Record<string, SubNetworkModuleRead>>({});
  // A run of the car before: the core ends it after the module being read,
  // and nothing of it is shown.
  const [leaving, setLeaving] = useState(false);
  const timer = useRef<ReturnType<typeof setInterval> | null>(null);
  const looking = useRef(false);
  const followed = useRef(false);
  // How many of the run's modules were handed on already.
  const told = useRef(0);

  const clearTimer = useCallback(() => {
    if (timer.current !== null) {
      clearInterval(timer.current);
      timer.current = null;
    }
  }, []);
  useEffect(() => clearTimer, [clearTimer]);

  const failed = useCallback((error: unknown, subNetwork?: string) => {
    setSnapshot((previous) => ({
      ...previous,
      subNetwork: subNetwork ?? previous.subNetwork,
      state: "FINISHED",
      current: null,
      error: {
        category: "INTERNAL_FAILURE",
        message: "The modules behind the gateway are not read",
        technicalDetails: error instanceof Error ? error.message : String(error),
        stage: "FRONTEND_COMMAND",
      },
    }));
  }, []);

  const over = useCallback(() => {
    clearTimer();
    followed.current = false;
    setLeaving(false);
    void onEnded();
  }, [clearTimer, onEnded]);

  const take = useCallback(
    (next: SubNetworkReadSnapshot) => {
      if (followed.current) {
        const fresh = next.modules.slice(told.current);
        told.current = next.modules.length;
        // One its gateway does not name was not asked: the map says so, and
        // there is no answer of it to hand on.
        const shown = fresh.filter((row) => ["ANSWERED", "SILENT", "NOT_LISTED"].includes(row.outcome));
        if (shown.length > 0) {
          setRows((before) => ({
            ...before,
            ...Object.fromEntries(shown.map((row) => [row.ecuFamily, row])),
          }));
          for (const row of shown) if (row.outcome !== "NOT_LISTED") onRead(row.read);
        }
        setSnapshot(next);
      }
      if (next.state !== "RUNNING" && !next.reportAvailable) over();
    },
    [onRead, over],
  );

  const look = useCallback(() => {
    if (looking.current) return;
    looking.current = true;
    void client
      .getState()
      .then(take)
      .catch((error: unknown) => {
        if (followed.current) failed(error);
        over();
      })
      .finally(() => {
        looking.current = false;
      });
  }, [client, failed, over, take]);

  const start = useCallback(
    async (subNetwork: string) => {
      // One run at a time, also one that is only being left.
      if (timer.current !== null) return;
      told.current = 0;
      try {
        const started = await client.start(subNetwork, vehicle);
        if (started.state !== "RUNNING" || started.error !== null) {
          // Refused: what came with the reason may be another run's progress.
          setSnapshot({ ...createSubNetworkSnapshot(), subNetwork, error: started.error });
          void onEnded();
          return;
        }
        followed.current = true;
        setSnapshot(started);
        timer.current = setInterval(look, lookEveryMs);
      } catch (error) {
        failed(error, subNetwork);
      }
    },
    [client, failed, look, lookEveryMs, onEnded, vehicle],
  );

  /** Stop after the module being read: its gateway is left as after any. */
  const stop = useCallback(async () => {
    try {
      setSnapshot(await client.finish());
    } catch (error) {
      failed(error);
    }
  }, [client, failed]);

  /** Another car: what was read is not about it, and nothing more is read. */
  const forget = useCallback(() => {
    if (followed.current) {
      followed.current = false;
      setLeaving(true);
      void client.finish().catch(() => {
        // The run ends by itself; its record is the core's either way.
      });
    }
    setRows({});
    setSnapshot(createSubNetworkSnapshot());
  }, [client]);

  return {
    snapshot,
    rows,
    /** The gateway is in use: nothing else is to be sent through it. */
    inUse: snapshot.state === "RUNNING" || leaving,
    start,
    stop,
    forget,
  };
}
