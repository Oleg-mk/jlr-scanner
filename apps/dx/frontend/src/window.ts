import { useMemo, useSyncExternalStore } from "react";

const never = () => () => undefined;

/** Whether the window is such as the rule of the stylesheet asks, followed while it is made larger and smaller. */
export function useWindow(rule: string): boolean {
  const [told, is] = useMemo(() => {
    if (typeof window.matchMedia !== "function") return [never, () => false] as const;
    const asked = window.matchMedia(rule);
    const follow = (changed: () => void) => {
      asked.addEventListener("change", changed);
      return () => asked.removeEventListener("change", changed);
    };
    return [follow, () => asked.matches] as const;
  }, [rule]);
  return useSyncExternalStore(told, is);
}
