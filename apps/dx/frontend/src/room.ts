import { useLayoutEffect, useRef, useState, type RefObject } from "react";

export interface Room {
  width: number;
  height: number;
}

/** The room a drawing has, followed as the window changes: it is drawn as large as it allows, its words always of one size. */
export function useRoom(): [RefObject<HTMLDivElement | null>, Room] {
  const box = useRef<HTMLDivElement>(null);
  const [room, setRoom] = useState<Room>({ width: 0, height: 0 });
  useLayoutEffect(() => {
    const plan = box.current;
    if (plan === null) return;
    const measure = () => {
      const { width, height } = plan.getBoundingClientRect();
      setRoom((was) => (was.width === width && was.height === height ? was : { width, height }));
    };
    measure();
    // The tests' page has no layout, and nothing to follow.
    if (typeof ResizeObserver === "undefined") return;
    const follow = new ResizeObserver(measure);
    follow.observe(plan);
    return () => follow.disconnect();
  }, []);
  return [box, room];
}
