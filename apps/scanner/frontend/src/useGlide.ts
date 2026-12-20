import { useEffect, type RefObject } from "react";
import { startGlide } from "../../../look/glide";

/** The plates of the work: the page comes to rest on their tops, and on the name of a section. */
const BLOCKS = [
  ".flow-section-heading",
  ".flow-two-up",
  ".vehicle-card",
  ".cockpit",
  ".battery-panel",
  ".mileage-panel",
  ".passport-panel",
  ".ccf-panel",
  ".live-read-panel",
  ".standard-obd-panel",
  ".report-panel",
].join(", ");

/** What scrolls as the computer has it: the menu, a window, the lists one chooses from. */
const OWN = ".side-steps, .modal, table.live-read-identifiers, .report-preview, .technical-details__raw code";

/**
 * ProwlOne DX's scroll (`apps/look/glide.ts`) on this application's page: the
 * work scrolls by itself beside the column, and as one document in a narrow
 * window, under the bar.
 */
export function useGlide(shell: RefObject<HTMLElement | null>): void {
  useEffect(() => {
    const root = shell.current;
    if (root === null || typeof window.matchMedia !== "function") return;
    const work = root.querySelector<HTMLElement>(".flow-body");
    const bar = root.querySelector<HTMLElement>(".app-header");
    if (work === null || bar === null) return;
    const alone = () => getComputedStyle(work).overflowY === "auto";
    return startGlide(root, {
      page: () => (alone() ? work : (document.scrollingElement as HTMLElement)),
      under: () => (alone() ? 0 : bar.offsetHeight + 8),
      rows: ".rows",
      blocks: BLOCKS,
      own: OWN,
    });
  }, [shell]);
}
