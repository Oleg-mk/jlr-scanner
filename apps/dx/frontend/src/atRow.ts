import { useLayoutEffect, useRef, type RefObject } from "react";
import { standAt } from "./scroll";

/** A list that comes after its page has opened stands at the row that was asked for, as those there from the first do. */
export function useAtRow(row: string): RefObject<HTMLDivElement | null> {
  const box = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const there = box.current?.querySelector<HTMLElement>(row);
    if (box.current && there) standAt(box.current, there);
  }, [row]);
  return box;
}
