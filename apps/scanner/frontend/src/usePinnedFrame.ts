import { useEffect, type RefObject } from "react";

/**
 * Below 1100 px the page is the scroller and the head of the plate holds the
 * top of the window, the row of steps right under it, the long reads' headings
 * under both (the first tester, 2026-12-01: the voltage in view the whole time,
 * as SDD keeps it). Those two heights change with the language and the width,
 * so they are measured, not guessed: the shell carries them as two custom
 * properties the stylesheet reads for the offsets.
 */
export const HEADER_HEIGHT_PROPERTY = "--app-header-height";
export const RAIL_HEIGHT_PROPERTY = "--flow-rail-height";

export function usePinnedFrame(shell: RefObject<HTMLElement | null>): void {
  useEffect(() => {
    const root = shell.current;
    if (root === null || typeof ResizeObserver === "undefined") {
      return;
    }
    const header = root.querySelector<HTMLElement>(".app-header");
    const rail = root.querySelector<HTMLElement>(".flow-rail");
    const measure = () => {
      root.style.setProperty(HEADER_HEIGHT_PROPERTY, `${header?.offsetHeight ?? 0}px`);
      root.style.setProperty(RAIL_HEIGHT_PROPERTY, `${rail?.offsetHeight ?? 0}px`);
    };
    measure();
    const observer = new ResizeObserver(measure);
    if (header) observer.observe(header);
    if (rail) observer.observe(rail);
    return () => observer.disconnect();
  }, [shell]);
}
