import { useState } from "react";
import { flushSync } from "react-dom";
import { changeLook, storedLook } from "../../../../look/day";
import { t, useLanguage } from "../i18n";

/**
 * The day, switched on and off beside the languages: outdoors by the car a dark
 * screen gives back the sky. A latch like the others, its sun lit while it is on.
 */
export function DaySwitch() {
  useLanguage();
  const [look, setLook] = useState(storedLook);
  const day = look === "day";
  const name = t("Day look, for bright light");
  const turn = () => {
    const next = day ? "night" : "day";
    // Drawn within the change itself, so that the old look fades with its sun.
    changeLook(next, () => flushSync(() => setLook(next)));
  };
  return (
    <button type="button" className="day-switch" aria-pressed={day} aria-label={name} title={name} onClick={turn}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <circle cx="12" cy="12" r="4.2" />
        <path d="M12 2.8v2.4M12 18.8v2.4M2.8 12h2.4M18.8 12h2.4M5.5 5.5l1.7 1.7M16.8 16.8l1.7 1.7M5.5 18.5l1.7-1.7M16.8 7.2l1.7-1.7" />
      </svg>
    </button>
  );
}
