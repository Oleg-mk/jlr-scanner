import { describe, expect, it } from "vitest";
import blocks from "./blocks.json";
import codes from "./codes.json";
import counted from "./counted.json";
import reasons from "./reasons.json";
import table from "./words.json";
import { setLanguage, small } from "./words";

/**
 * Three languages, one at a time on the screen (the owner, 2026-12-08). A word
 * written in the code and missing from the table would stand in Ukrainian
 * between English ones, and nobody would be told.
 */
const sources = Object.entries(
  import.meta.glob<string>(["./*.ts", "./*.tsx", "./show/*.ts", "./show/*.tsx", "!./*.test.*", "!./contracts.generated.ts"], { query: "?raw", import: "default", eager: true }),
);
const text = sources.map(([, source]) => source).join("\n");
const STRING = String.raw`"((?:[^"\\]|\\.)*)"`;
const found = (pattern: string, groups = [1]): string[] =>
  [...text.matchAll(new RegExp(pattern, "g"))].flatMap((match) => groups.map((at) => JSON.parse(`"${match[at]}"`) as string));

const said = new Set([
  ...found(String.raw`\b(?:T|W)\(\s*${STRING}`),
  ...found(String.raw`\bT\([^"()]*\?\s*${STRING}\s*:\s*${STRING}`, [1, 2]),
  ...found(String.raw`\blabel=${STRING}`),
  // The tiles before a check, named in a list.
  "Блоків відомо",
  "Без кодів",
  "Коди несправностей",
  "Не відповідають",
]);
const cyrillic = /[а-яіїєґ]/i;
const rows = Object.entries(table as Record<string, string[]>);
const places = (words: string) => (words.match(/\{\w+\}/g) ?? []).sort();

describe("the words of the application", () => {
  it("has every word it says in all three languages", () => {
    expect(said.size).toBeGreaterThan(150);
    expect([...said].filter((word) => cyrillic.test(word) && !(word in table))).toEqual([]);
    expect(rows.filter(([, others]) => others.length !== 2 || others.some((word) => word.trim() === ""))).toEqual([]);
  });

  it("keeps no word it does not say", () => {
    expect(rows.map(([word]) => word).filter((word) => !said.has(word))).toEqual([]);
  });

  it("fills the same places in every language", () => {
    for (const [word, others] of rows) for (const other of others) expect(places(other), other).toEqual(places(word));
  });

  it("has the forms that go with a number", () => {
    const asked = new Set(found(String.raw`\bcounts\(\s*[^,]+,\s*${STRING}`));
    expect([...asked].sort()).toEqual(Object.keys(counted).sort());
    for (const { en, ru } of Object.values(counted)) expect([en.length, ru.length]).toEqual([2, 3]);
  });

  it("leaves no Ukrainian in the English and no Ukrainian letters in the Russian", () => {
    const wordings = [
      ...rows.map(([uk, others]) => [uk, ...others]),
      ...Object.values(blocks.names),
      ...Object.values(blocks.onOneCar).flatMap((one) => Object.values(one)),
      ...Object.values(reasons),
      ...Object.values(codes).flatMap((one) => Object.values(one).filter((part) => Array.isArray(part))),
    ] as string[][];
    for (const [, en, ru] of wordings) {
      expect(en).not.toMatch(cyrillic);
      expect(ru).not.toMatch(/[іїєґ]/i);
    }
  });

  it("begins a name small inside a line, and leaves a name of its own as it is", () => {
    setLanguage("uk");
    expect(["Подушки безпеки", "ABS", "Rear left height sensor"].map(small)).toEqual(["подушки безпеки", "ABS", "Rear left height sensor"]);
    setLanguage("en");
    expect(["Air suspension", "Terrain Response", "Digital audio — module C"].map(small)).toEqual(["air suspension", "Terrain Response", "digital audio — module C"]);
  });

  it("speaks to a car's owner: no word of the workshop, none of the kitchen", () => {
    const uk = rows.map(([word]) => word).filter((word) => word !== "Модулі / мережа");
    expect(uk.filter((word) => /модул|\bECU\b|\bDTC\b|\bSDD\b|\bCCF\b|\bU(?:DS)\b|умовн|приклад|демо|ніколи|назавжди|щиток|бібліотек/i.test(word))).toEqual([]);
    const en = rows.map(([, [word]]) => word);
    expect(en.filter((word) => /not checked|library|example|demo|never|forever/i.test(word))).toEqual([]);
  });
});
