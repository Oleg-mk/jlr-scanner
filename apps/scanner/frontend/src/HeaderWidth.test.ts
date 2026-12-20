import { afterEach, describe, expect, it } from "vitest";
import { languages, setCurrentLanguage, t, type Language } from "./i18n";

/**
 * The bar's keys keep their place in every language (2026-09-18).
 *
 * Measured on the owner's window: switching English to Russian moved the
 * left edge of the header row by 205 points, because each capsule was as
 * wide as its own text and every language writes a different length. Since
 * the bar is the one of ProwlOne DX (2026-12-20) the words that vary stand
 * first, at the left of the row, and the battery, the service mode and the
 * languages after them, at the edge, hold still: the battery and the language
 * plate are of one size, and the service mode reserves the width of its
 * longest word - but only while every word still fits inside what was
 * reserved. The first one to outgrow it starts the movement again, silently.
 *
 * A unit test cannot measure a rendered key, so it counts characters against
 * the budget the reservation was measured from: 176 points reserved, the
 * longest measured "Сервисный режим" while it is on, at 174 points and 15
 * characters. A label that needs more is not wrong — it means the reservation
 * in `styles.css` has to be measured and widened in the same change.
 */

const BUTTON_LIMIT = 15;

/** Every state the adapter and library badges can show. */
const BADGES = [
  "Adapter ready",
  "Board unverified",
  "Adapter found",
  "Connecting…",
  "Adapter error",
  "No adapter",
  "Bench",
  "Library",
  "Library: built-in",
  "Library: failed",
];

/** The keys that hold the width of their longest word. */
const BUTTONS = ["Service mode"];

function measure(keys: string[], limit: number) {
  const over: string[] = [];
  for (const { id } of languages) {
    setCurrentLanguage(id as Language);
    for (const key of keys) {
      const text = t(key);
      if (text.length > limit) over.push(`${id}: "${text}" (${text.length})`);
    }
  }
  return over;
}

describe("the bar keeps its keys in place in every language", () => {
  afterEach(() => {
    setCurrentLanguage("en");
  });

  it("has no button longer than the width reserved for it", () => {
    expect(measure(BUTTONS, BUTTON_LIMIT)).toEqual([]);
  });

  it("translates every one of them, so none falls back to English", () => {
    const untranslated: string[] = [];
    for (const { id } of languages) {
      if (id === "en") continue;
      setCurrentLanguage(id as Language);
      for (const key of [...BADGES, ...BUTTONS]) {
        if (t(key) === key) untranslated.push(`${id}: ${key}`);
      }
    }
    expect(untranslated).toEqual([]);
  });
});
