/**
 * The two looks (`look.css`): the night, in which the applications were drawn,
 * and the day, for bright light (the owner, 2026-12-20). The night is what a
 * first start has; the choice is the person's and is remembered.
 */
export type Look = "day" | "night";

const KEY = "prowlone.look";

/** The look that was chosen last; the night where none was, or none can be read. */
export function storedLook(): Look {
  try {
    return window.localStorage.getItem(KEY) === "day" ? "day" : "night";
  } catch {
    return "night";
  }
}

/** Put a look on the page. Before the first drawing, so that no other is seen. */
export function putOn(look: Look): void {
  if (look === "day") document.documentElement.dataset.look = "day";
  else delete document.documentElement.dataset.look;
}

/**
 * Change the look for good. One fades into the other, all of the page at once;
 * where the computer is asked for less motion, or cannot, it simply changes.
 */
export function changeLook(look: Look, redraw: () => void): void {
  try {
    window.localStorage.setItem(KEY, look);
  } catch {
    // Not remembered, and worn all the same.
  }
  const change = () => {
    putOn(look);
    redraw();
  };
  const still =
    typeof window.matchMedia !== "function" ||
    window.matchMedia("(prefers-reduced-motion: reduce)").matches ||
    typeof document.startViewTransition !== "function";
  if (still) change();
  else document.startViewTransition(change);
}
