import { describe, expect, it } from "vitest";
import lookFile from "../../../look/look.css?raw";
import stylesFile from "./styles.css?raw";

/**
 * One look for the three applications (ADR-0047, amended 2026-12-20). Before
 * it ProwlOne had some forty sizes of type, 84 colours and 47 gradients, each
 * added for a good reason on a different day. The look holds what there is to
 * choose from; this file holds the application to it.
 */
const bare = (css: string) => css.replace(/\/\*[\s\S]*?\*\//g, "");
const look = bare(lookFile);
const styles = bare(stylesFile);

const values = (css: string, property: string) =>
  [...css.matchAll(new RegExp(`(?<=[;{\\s])${property}:\\s*([^;]+);`, "g"))].map((found) => found[1].trim());

/** What the look says once for all, and what the night and the day each say. */
const part = (opening: string): Map<string, string> => {
  const at = look.indexOf(opening);
  if (at < 0) throw new Error(`the look has no ${opening}`);
  const body = look.slice(at + opening.length, look.indexOf("\n}", at));
  return new Map([...body.matchAll(/--([\w-]+):\s*([^;]+);/g)].map((found) => [found[1], found[2].trim()]));
};
const always = part(":root {");
const LOOKS = { night: part(":root,\n.by-night {"), day: part(':root[data-look="day"] {') };
type LookName = keyof typeof LOOKS;

const token = (name: string, of: LookName = "night"): string => {
  const found = LOOKS[of].get(name) ?? always.get(name);
  if (found === undefined) throw new Error(`the ${of} has no --${name}`);
  return found;
};

function luminance(hex: string): number {
  const [red, green, blue] = [1, 3, 5]
    .map((at) => Number.parseInt(hex.slice(at, at + 2), 16) / 255)
    .map((part) => (part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4));
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
}

function contrast(one: string, other: string): number {
  const [light, dark] = [luminance(one), luminance(other)].sort((a, b) => b - a);
  return (light + 0.05) / (dark + 0.05);
}

/** A wash is laid over the plate: what is seen is the two together. */
function washed(wash: string, ground: string): string {
  const [red, green, blue, percent] = [...wash.matchAll(/[\d.]+/g)].map((part) => Number(part[0]));
  return `#${[red, green, blue]
    .map((part, index) => {
      const under = Number.parseInt(ground.slice(1 + index * 2, 3 + index * 2), 16);
      return Math.round(part * (percent / 100) + under * (1 - percent / 100)).toString(16).padStart(2, "0");
    })
    .join("")}`;
}

describe("the look the applications share", () => {
  it("is here to be looked at", () => {
    // A stylesheet the test run is not told to read comes back empty, and
    // every rule below would hold of nothing at all.
    expect(look.length).toBeGreaterThan(5_000);
    expect(styles.length).toBeGreaterThan(10_000);
  });

  it("has five sizes of type and two weights", () => {
    expect([...look.matchAll(/--type-\w+:\s*(\d+)px;/g)].map((found) => Number(found[1]))).toEqual([12, 14, 16, 20, 28]);
    expect([token("weight"), token("weight-strong")]).toEqual(["400", "600"]);
  });

  it("has a day for every name of the night, and no other", () => {
    expect([...LOOKS.day.keys()].sort()).toEqual([...LOOKS.night.keys()].sort());
    expect(look).toMatch(/:root,\s*\.by-night \{\s*color-scheme: dark;/);
    expect(look).toMatch(/:root\[data-look="day"\] \{\s*color-scheme: light;/);
  });

  it.each(["night", "day"] as const)("can be read by %s: every ink on every ground it stands on", (of) => {
    const grounds = ["page", "bar", "side", "plate", "well", "row-on"].map((name) => [name, token(name, of)] as const);
    const faint: string[] = [];
    for (const ink of ["ink", "ink-body", "ink-quiet", "ink-faint", "gold", "green", "amber", "red"]) {
      for (const [name, ground] of grounds) {
        const ratio = contrast(token(ink, of), ground);
        if (ratio < 4.5) faint.push(`${ink} on ${name}: ${ratio.toFixed(2)}`);
      }
    }
    for (const [ink, wash] of [["green", "green-wash"], ["amber", "amber-wash"], ["red", "red-wash"], ["ink-quiet", "green-wash"], ["ink-quiet", "amber-wash"], ["ink", "red-wash"]]) {
      const ratio = contrast(token(ink, of), washed(token(wash, of), token("plate", of)));
      if (ratio < 4.5) faint.push(`${ink} on ${wash}: ${ratio.toFixed(2)}`);
    }
    for (const [ink, ground] of [["on-gold", "gold"], ["gold-light", "gold-ground"], ["key-plain-ink", "good"], ["ink", "note"], ["gold", "note"], ["amber", "note-low"], ["ink", "note-low"]]) {
      const ratio = contrast(token(ink, of), token(ground, of));
      if (ratio < 4.5) faint.push(`${ink} on ${ground}: ${ratio.toFixed(2)}`);
    }
    for (const [ink, key] of [["key-gold-ink", "key-gold"], ["key-plain-ink", "key-plain"], ["amber", "key-plain"], ["key-red-ink", "key-red"]]) {
      for (const [shade] of token(key, of).matchAll(/#[0-9a-f]{6}/g)) {
        const ratio = contrast(token(ink, of), shade);
        // The word stands in the middle of a key; its lit edge and its shade pass under no letter.
        if (ratio < 3) faint.push(`${ink} on ${shade}: ${ratio.toFixed(2)}`);
      }
    }
    expect(faint).toEqual([]);
  });
});

describe("ProwlOne's own stylesheet", () => {
  it("names a colour by its meaning and never writes one", () => {
    expect(styles.match(/#[0-9a-fA-F]{3,8}\b|\b(?:rgba?|hsla?|oklch|color-mix)\(|gradient\(/g) ?? []).toEqual([]);
  });

  it("takes its sizes of type, weights, faces and corners from the look", () => {
    const allowed: Record<string, RegExp> = {
      "font-size": /^var\(--type-(?:note|text|title|value|head)\)$/,
      "font-weight": /^var\(--weight(?:-strong)?\)$/,
      "font-family": /^var\(--face(?:-code)?\)$/,
      "border-radius": /^(?:(?:0|var\(--corner(?:-\w+)?\))\s*)+$/,
    };
    for (const [property, rule] of Object.entries(allowed)) {
      expect(values(styles, property).filter((value) => !rule.test(value)), property).toEqual([]);
    }
  });

  it("asks for nothing the look does not have", () => {
    const given = new Set([...`${look}${styles}`.matchAll(/(--[\w-]+)\s*:/g)].map((found) => found[1]));
    // Set by the page: the bar's measured height, and how far a needle has gone.
    // And, of each tile and each key, how many stand in its row or what share it takes.
    given.add("--app-header-height").add("--dial-sweep").add("--page-room");
    given.add("--rows-name").add("--rows-head").add("--rows-end").add("--rows-over");
    given.add("--of-six").add("--of-four").add("--of-two").add("--of-wide").add("--of-narrow").add("--of-three");
    const asked = [...`${look}${styles}`.matchAll(/var\((--[\w-]+)/g)].map((found) => found[1]);
    expect([...new Set(asked)].filter((name) => !given.has(name))).toEqual([]);
  });
});
