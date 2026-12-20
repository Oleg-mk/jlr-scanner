/**
 * The gold frame is for the keyboard: it tells a person who moves by Tab where
 * they are. After a click it tells nothing, and a field keeps it when the
 * choice is long made, as if something there were on (the owner, 2026-12-20).
 *
 * A browser draws it on a field in both cases, so the page itself says which of
 * the two was used last, and `look.css` leaves the frame out after a click.
 */
export function startFrame(): () => void {
  const page = document.documentElement;
  const byPointer = () => {
    page.dataset.by = "pointer";
  };
  const byKeys = (event: KeyboardEvent) => {
    if (event.key === "Tab") delete page.dataset.by;
  };
  const first = { capture: true, passive: true } as const;
  window.addEventListener("pointerdown", byPointer, first);
  window.addEventListener("keydown", byKeys, first);
  return () => {
    window.removeEventListener("pointerdown", byPointer, first);
    window.removeEventListener("keydown", byKeys, first);
    delete page.dataset.by;
  };
}
