import type { DecodedAttribute } from "./library";

/**
 * The owner's pictures of engines (2026-12-20, the ones ProwlOne DX shows) and
 * his table of which engine each car had in each span of years, under the word
 * SDD has for an engine of that shape: "X250 MY10", "V6DIESEL". Where one word
 * stands for two engines of those years - a 2.7 and a 3.0 - both are here with
 * their litres, and the picture waits until something says which: a picture is
 * never a guess.
 */
type EngineArt = Array<[picture: string, litres: number]>;

const ENGINE_ART: Record<string, Record<string, EngineArt>> = {
  "L319 MY05": {
    V6NA: [["406PN", 4.0]],
    V8NA: [["448PN", 4.4]],
    V6DIESEL: [["276DT", 2.7]],
  },
  "L319 MY10": {
    V6NA: [["406PN", 4.0]],
    V8NA: [["AJ133", 5.0]],
    V6DIESEL: [["276DT", 2.7], ["306DT", 3.0]],
  },
  "L319 MY12": {
    V8NA: [["AJ133", 5.0]],
    V6DIESEL: [["276DT", 2.7], ["306DT", 3.0]],
  },
  "L319 MY14": {
    V6SC: [["AJ126", 3.0]],
    V6DIESEL: [["306DT", 3.0]],
  },
  "L320 MY06": {
    V8SC: [["428PS", 4.2]],
    V8NA: [["448PN", 4.4]],
    V6DIESEL: [["276DT", 2.7]],
    V8DIESEL: [["368DT", 3.6]],
  },
  "L320 MY10": {
    V8NA: [["AJ133", 5.0]],
    V8SC: [["AJ133SC", 5.0]],
    V6DIESEL: [["306DT", 3.0]],
    V8DIESEL: [["368DT", 3.6]],
  },
  "L320 MY12": {
    V8NA: [["AJ133", 5.0]],
    V8SC: [["AJ133SC", 5.0]],
    V6DIESEL: [["306DT", 3.0]],
  },
  "L322 MY04.5": {
    V8NA: [["M62", 4.4]],
    STR6DIESEL: [["M57", 3.0]],
  },
  "L322 MY06": {
    V8SC: [["428PS", 4.2]],
    V8NA: [["448PN", 4.4]],
    STR6DIESEL: [["M57", 3.0]],
  },
  "L322 MY07": {
    V8SC: [["428PS", 4.2]],
    V8NA: [["448PN", 4.4]],
    V8DIESEL: [["368DT", 3.6]],
  },
  "L322 MY10": {
    V8NA: [["AJ133", 5.0]],
    V8SC: [["AJ133SC", 5.0]],
    V8DIESEL: [["368DT", 3.6], ["448DT", 4.4]],
  },
  "L359 MY07": {
    I6PETROL: [["SI6", 3.2]],
    I4DIESEL: [["DW12", 2.2]],
  },
  "L359 MY11": {
    GTDI: [["204PT", 2.0]],
    I6PETROL: [["SI6", 3.2]],
    I4DIESEL: [["DW12", 2.2]],
  },
  "L359 MY13": {
    GTDI: [["204PT", 2.0]],
    I4DIESEL: [["DW12", 2.2]],
  },
  "L405 MY13": {
    V8NA: [["AJ133", 5.0]],
    V8SC: [["AJ133SC", 5.0]],
    V6DIESEL: [["306DT", 3.0]],
    V8DIESEL: [["448DT", 4.4]],
  },
  "L405 MY14": {
    V6SC: [["AJ126", 3.0]],
    V8SC: [["AJ133SC", 5.0]],
    V6DIESEL: [["306DT", 3.0]],
    V8DIESEL: [["448DT", 4.4]],
    Hybrid: [["306DT-HEV", 3.0]],
  },
  "L405 MY16": {
    V6SC: [["AJ126", 3.0]],
    V8SC: [["AJ133SC", 5.0]],
    Hybrid: [["306DT-HEV", 3.0]],
    V6DIESEL: [["306DT", 3.0]],
    V8DIESEL: [["448DT", 4.4]],
  },
  "L494 MY14": {
    V6SC: [["AJ126", 3.0]],
    V8SC: [["AJ133SC", 5.0]],
    V6DIESEL: [["306DT", 3.0]],
    V8DIESEL: [["448DT", 4.4]],
    Hybrid: [["306DT-HEV", 3.0]],
  },
  "L494 MY16": {
    GTDI: [["AJ200P", 2.0]],
    V6SC: [["AJ126", 3.0]],
    V8SC: [["AJ133SC", 5.0]],
    Hybrid: [["306DT-HEV", 3.0]],
    V6DIESEL: [["306DT", 3.0]],
    V8DIESEL: [["448DT", 4.4]],
  },
  "L538 MY12": {
    GTDI: [["204PT", 2.0]],
    I4DIESEL: [["DW12", 2.2]],
  },
  "L538 MY14": {
    GTDI: [["204PT", 2.0]],
    I4DIESEL: [["DW12", 2.2]],
  },
  "L538 MY16": {
    GTDI: [["204PT", 2.0]],
    I4DIESEL: [["AJ200D", 2.0], ["DW12", 2.2]],
  },
  "L538 MY17": {
    GTDI: [["204PT", 2.0]],
    I4DIESEL: [["AJ200D", 2.0]],
  },
  "L538C MY16": {
    GTDI: [["204PT", 2.0]],
    I4DIESEL: [["AJ200D", 2.0]],
  },
  "L538JV MY16": {
    GTDI: [["204PT", 2.0]],
  },
  "L550 MY15": {
    GTDI: [["204PT", 2.0]],
    I4DIESEL: [["AJ200D", 2.0], ["DW12", 2.2]],
  },
  "L550 MY17": {
    GTDI: [["204PT", 2.0]],
    I4DIESEL: [["AJ200D", 2.0]],
  },
  "X150 MY06.5": {
    V8NA: [["AJV8-35", 3.5], ["AJV8-42", 4.2]],
    V8SC: [["AJV8-42SC", 4.2]],
  },
  "X150 MY10": {
    V8NA: [["AJ133", 5.0]],
    V8SC: [["AJ133SC", 5.0]],
  },
  "X152 MY14": {
    V6SC: [["AJ126", 3.0]],
    V8SC: [["AJ133SC", 5.0]],
  },
  "X152 MY16": {
    V6SC: [["AJ126", 3.0]],
    V8SC: [["AJ133SC", 5.0]],
  },
  "X202 MY02.5": {
    V6NA: [["AJ25", 2.5], ["AJ30-ST", 3.0]],
    V8NA: [["AJV8-42", 4.2]],
    V8SC: [["AJV8-42SC", 4.2]],
  },
  "X202 MY04": {
    V6NA: [["AJ25", 2.5], ["AJ30-ST", 3.0]],
    V8NA: [["AJV8-42", 4.2]],
    V8SC: [["AJV8-42SC", 4.2]],
    V6DIESEL: [["276DT", 2.7]],
  },
  "X202 MY06": {
    V6NA: [["AJ30-ST", 3.0]],
    V8NA: [["AJV8-42", 4.2]],
    V8SC: [["AJV8-42SC", 4.2]],
    V6DIESEL: [["276DT", 2.7]],
  },
  "X250 MY08": {
    V6NA: [["AJ30-XF", 3.0]],
    V8NA: [["AJV8-42", 4.2]],
    V8SC: [["AJV8-42SC", 4.2]],
    V6DIESEL: [["276DT", 2.7]],
  },
  "X250 MY10": {
    V6NA: [["AJ30-XF", 3.0]],
    V8NA: [["AJV8-42", 4.2], ["AJ133", 5.0]],
    V8SC: [["AJ133SC", 5.0]],
    V6DIESEL: [["306DT", 3.0]],
  },
  "X250 MY12": {
    V6NA: [["AJ30-XF", 3.0]],
    V8NA: [["AJ133", 5.0]],
    V8SC: [["AJ133SC", 5.0]],
    I4DIESEL: [["DW12", 2.2]],
    V6DIESEL: [["306DT", 3.0]],
  },
  "X250 MY13": {
    GTDI: [["204PT", 2.0]],
    V6SC: [["AJ126", 3.0]],
    V8SC: [["AJ133SC", 5.0]],
    I4DIESEL: [["DW12", 2.2]],
    V6DIESEL: [["306DT", 3.0]],
  },
  "X260 MY16": {
    GTDI: [["204PT", 2.0]],
    V6SC: [["AJ126", 3.0]],
    I4DIESEL: [["AJ200D", 2.0]],
    V6DIESEL: [["306DT", 3.0]],
  },
  "X350 MY02.5": {
    V6NA: [["AJ30-ST", 3.0]],
    V8NA: [["AJV8-35", 3.5], ["AJV8-42", 4.2]],
    V8SC: [["AJV8-42SC", 4.2]],
  },
  "X350 MY06": {
    V6NA: [["AJ30-ST", 3.0]],
    V8NA: [["AJV8-35", 3.5], ["AJV8-42", 4.2]],
    V8SC: [["AJV8-42SC", 4.2]],
    V6DIESEL: [["276DT", 2.7]],
  },
  "X350 MY08": {
    V6NA: [["AJ30-ST", 3.0]],
    V8NA: [["AJV8-35", 3.5], ["AJV8-42", 4.2]],
    V8SC: [["AJV8-42SC", 4.2]],
    V6DIESEL: [["276DT", 2.7]],
  },
  "X351 MY10": {
    V6NA: [["AJ30-ST", 3.0]],
    V8NA: [["AJ133", 5.0]],
    V8SC: [["AJ133SC", 5.0]],
    V6DIESEL: [["306DT", 3.0]],
  },
  "X351 MY13": {
    GTDI: [["204PT", 2.0]],
    V6SC: [["AJ126", 3.0]],
    V8NA: [["AJ133", 5.0]],
    V8SC: [["AJ133SC", 5.0]],
    V6DIESEL: [["306DT", 3.0]],
  },
  "X351 MY16": {
    GTDI: [["204PT", 2.0]],
    V6SC: [["AJ126", 3.0]],
    V8SC: [["AJ133SC", 5.0]],
    V6DIESEL: [["306DT", 3.0]],
  },
  "X400 MY04": {
    TDCi: [["ZSD420", 2.0], ["ZSD422", 2.2]],
  },
  "X760 MY16": {
    GTDI: [["204PT", 2.0]],
    V6SC: [["AJ126", 3.0]],
    I4DIESEL: [["AJ200D", 2.0]],
  },
  "X760 MY17": {
    GTDI: [["204PT", 2.0]],
    V6SC: [["AJ126", 3.0]],
    I4DIESEL: [["AJ200D", 2.0]],
  },
  "X761 MY17": {
    GTDI: [["204PT", 2.0]],
    V6SC: [["AJ126", 3.0]],
    I4DIESEL: [["AJ200D", 2.0]],
    V6DIESEL: [["306DT", 3.0]],
  },
  // The browser demo's synthetic car wears the XF's diesel.
  "SYNTHA MY10": { SYNTHENGINE: [["306DT", 3.0]] },
};

const litres = (found: RegExpExecArray | null) =>
  found === null ? null : Number(found[1].replace(",", "."));

/** The litres a decoded VIN states anywhere: "3.0L V6 Diesel" is 3. */
function litresOfVin(decoded: DecodedAttribute[]): number | null {
  for (const { value } of decoded) {
    const stated = litres(/(\d[.,]\d)\s*(?:l\b|liter|litre|л)/i.exec(value));
    if (stated !== null) return stated;
  }
  return null;
}

/**
 * The picture of the chosen engine; `null` where none is known, or not which.
 * The chosen variant is SDD's own word for the litres ("2.7L", "3L") and says
 * them first; a VIN decides only between two.
 */
export function engineImageUrl(
  programme: string,
  breakpoint: string | null,
  powertrain: string | null,
  variant: string | null = null,
  decoded: DecodedAttribute[] = [],
): string | null {
  if (breakpoint === null || powertrain === null) return null;
  // SDD writes a half year both ways, "MY02.5" and "MY02_5".
  const car = `${programme.trim()} ${breakpoint.trim().replace("_", ".")}`.toUpperCase();
  const art = ENGINE_ART[car]?.[powertrain.trim()] ?? [];
  const size =
    litres(/^\s*(\d(?:[.,]\d)?)\s*l\b/i.exec(variant ?? "")) ?? (art.length > 1 ? litresOfVin(decoded) : null);
  const known = size === null ? art : art.filter(([, own]) => own === size);
  return known.length === 1 ? `/engines/${known[0][0]}.webp` : null;
}
