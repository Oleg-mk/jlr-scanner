import { describe, expect, it } from "vitest";
import lookFile from "../../../look/look.css?raw";
import pageFile from "./dx.css?raw";

/** The page wears the look the three applications share (ADR-0047, amended 2026-12-20). */
const bare = (css: string) => css.replace(/\/\*[\s\S]*?\*\//g, "");
const look = bare(lookFile);
const page = bare(pageFile);
const values = (property: string) =>
  [...page.matchAll(new RegExp(`(?<=[;{\\s])${property}:\\s*([^;}]+)`, "g"))].map((found) => found[1].trim());

describe("the page's own stylesheet", () => {
  it("is here to be looked at", () => {
    expect(look.length).toBeGreaterThan(5_000);
    expect(page.length).toBeGreaterThan(30_000);
  });

  it("asks for nothing the look does not have", () => {
    const given = new Set([...`${look}${page}`.matchAll(/(--[\w-]+)\s*:/g)].map((found) => found[1]));
    // Measured and set by the page while it stands.
    for (const name of ["--under", "--thh", "--endgap", "--dcol", "--dsz", "--lvfill", "--lvh", "--a"]) given.add(name);
    const asked = [...page.matchAll(/var\((--[\w-]+)/g)].map((found) => found[1]);
    expect([...new Set(asked)].filter((name) => !given.has(name))).toEqual([]);
  });

  it("has the five sizes of type and the two weights", () => {
    expect([...new Set(values("font-size"))].filter((size) => /^\d/.test(size)).map(Number.parseFloat).sort((a, b) => a - b)).toEqual([12, 14, 16, 20, 28]);
    expect([...new Set(values("font-weight"))].filter((weight) => /^\d/.test(weight)).sort()).toEqual(["400", "600"]);
  });

  it("writes its own colours in one place only", () => {
    const named = page.slice(page.indexOf(":root{--trace"), page.indexOf("}", page.indexOf(":root{--trace")));
    const written = (css: string) => css.match(/#[0-9a-fA-F]{3,8}\b/g) ?? [];
    expect(written(page).filter((colour) => colour !== "#000").length).toBe(written(named).length);
  });
});
