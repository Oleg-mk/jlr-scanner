import { useEffect, type RefObject } from "react";

/**
 * In a narrow window the page is the scroller and the bar with the session's
 * state holds the top of the window, the long reads' headings right under it
 * (the first tester, 2026-12-01: the voltage in view the whole time, as SDD
 * keeps it). The bar's height changes with the language and the width, so it
 * is measured, not guessed: the shell carries it as a custom property the
 * stylesheet reads for the offsets.
 */
export const HEADER_HEIGHT_PROPERTY = "--app-header-height";

export function usePinnedFrame(shell: RefObject<HTMLElement | null>): void {
  useEffect(() => {
    const root = shell.current;
    const header = root?.querySelector<HTMLElement>(".app-header") ?? null;
    if (root === null || header === null || typeof ResizeObserver === "undefined") {
      return;
    }
    const measure = () => {
      root.style.setProperty(HEADER_HEIGHT_PROPERTY, `${header.offsetHeight}px`);
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(header);
    return () => observer.disconnect();
  }, [shell]);
}
