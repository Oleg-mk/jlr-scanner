import type { CaptureSnapshot } from "./capture";
import { t } from "./i18n";
import type { ModuleSurveyEntry } from "./library";
import type { ModuleReadSnapshot } from "./moduleRead";

/**
 * A pair of pins on which a whole check got no answer. Twenty-eight modules
 * "no answer" one by one say nothing together; one line about the bus does
 * (the L322 tester, issue #1, 2026-12-11).
 */
export interface SilentBus {
  routeId: string;
  pins: string | null;
  /** How many modules were asked on it. */
  asked: number;
  /**
   * Whether the requests got onto the bus, by the adapter's own word. Null
   * where the adapter said so of no request on any bus: its silence then
   * tells nothing.
   */
  reached: "none" | "some" | null;
}

/** A silent bus, and what listening to it heard. */
export interface SilentBusNotice extends SilentBus {
  heard: CaptureSnapshot | null;
}

/** Fewer modules than this on a pair, all silent, is those modules. */
const SILENT_BUS_MODULES = 3;

/** How long a silent bus is listened to, in seconds. */
export const SILENT_BUS_SECONDS = 3;

const CAN_ROUTES: Record<string, string> = { "hs-can": "HS-CAN", "ms-can": "MS-CAN" };

/** The buses of one check on which every module asked stayed silent. */
export function silentBuses(
  asked: { module: ModuleSurveyEntry; snapshot: ModuleReadSnapshot }[],
): SilentBus[] {
  const told = asked.some(({ snapshot }) => snapshot.requestReachedBus === true);
  return Object.keys(CAN_ROUTES).flatMap((routeId) => {
    const onRoute = asked.filter(({ module }) => module.backendRoute === routeId);
    if (
      onRoute.length < SILENT_BUS_MODULES ||
      !onRoute.every(({ snapshot }) => snapshot.error?.category === "NO_RESPONSE_FROM_ECU")
    ) {
      return [];
    }
    const some = onRoute.some(({ snapshot }) => snapshot.requestReachedBus === true);
    return [
      {
        routeId,
        pins: onRoute[0]?.module.pins ?? null,
        asked: onRoute.length,
        reached: some ? "some" : told ? "none" : null,
      } satisfies SilentBus,
    ];
  });
}

/**
 * What is known about the silent bus, and no cause: a cable, the car's own
 * bus and this application all look the same from here.
 */
export function silentBusText(notice: SilentBusNotice): string {
  const name = CAN_ROUTES[notice.routeId] ?? notice.routeId;
  const bus = notice.pins === null ? name : t("{bus} (pins {pins})", { bus: name, pins: notice.pins });
  const parts = [t("{bus}: none of the {count} modules answered.", { bus, count: notice.asked })];
  if (notice.reached === "none") parts.push(t("No request got onto this bus."));
  if (notice.reached === "some") parts.push(t("The requests got onto this bus."));
  const heard = notice.heard;
  if (heard === null) return parts.join(" ");
  if (heard.state !== "COMPLETED") {
    parts.push(t("It could not be listened to."));
  } else if (heard.frames > 0) {
    parts.push(
      t("Listened to for {seconds} s: there is traffic on it, about {rate} frames a second.", {
        seconds: SILENT_BUS_SECONDS,
        rate: heard.framesPerSecond,
      }),
    );
  } else {
    parts.push(t("Listened to for {seconds} s: nothing was heard.", { seconds: SILENT_BUS_SECONDS }));
  }
  return parts.join(" ");
}
