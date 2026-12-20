import { useEffect, useRef, useState } from "react";

/**
 * A long read is on screen when it arrives, and goes away on one button.
 *
 * The whole-car reads — the passports, the mileage — are a table per module
 * and dozens of rows in each. Left on screen for the rest of the session
 * they bury everything under them, and the owner said so (2026-09-18). Put
 * away by default they are worse: a read that takes half a minute would
 * finish with nothing visibly happening.
 *
 * So: shown when a read arrives, and closed by the person when they have
 * seen it. Reading again brings it back, because the person asked for it
 * again.
 *
 * The two longest are the exception (2026-12-20). A car's passports are some
 * 650 rows and its configuration 1,200, and they stood between the map and
 * everything below it: a tester turned the wheel for minutes and did not come
 * to the live readings. Since 2026-12-17 a window says that a read has ended
 * and what it came to, so these wait, closed, until somebody asks for them.
 *
 * @param asked For such a list: how many times the person has asked to see
 * it, from that window.
 */
export function useReadOpen(readings: number, asked?: number) {
  const waits = asked !== undefined;
  const [open, setOpen] = useState(!waits);
  const seen = useRef(readings);
  useEffect(() => {
    if (readings === seen.current) return;
    seen.current = readings;
    if (readings > 0 && !waits) setOpen(true);
  }, [readings, waits]);
  const shown = useRef(asked);
  useEffect(() => {
    if (asked === shown.current) return;
    shown.current = asked;
    setOpen(true);
  }, [asked]);
  return [open, setOpen] as const;
}
