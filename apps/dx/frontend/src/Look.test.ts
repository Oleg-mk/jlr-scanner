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
    for (const name of ["--under", "--headat", "--thh", "--endgap", "--dcol", "--dsz", "--lvfill", "--lvh", "--a", "--row", "--col", "--k"]) given.add(name);
    const asked = [...page.matchAll(/var\((--[\w-]+)/g)].map((found) => found[1]);
    expect([...new Set(asked)].filter((name) => !given.has(name))).toEqual([]);
  });

  it("has the five sizes of type and the two weights", () => {
    expect([...new Set(values("font-size"))].filter((size) => /^\d/.test(size)).map(Number.parseFloat).sort((a, b) => a - b)).toEqual([12, 14, 16, 20, 28]);
    expect([...new Set(values("font-weight"))].filter((weight) => /^\d/.test(weight)).sort()).toEqual(["400", "600"]);
  });

  it("gives the columns of the codes widths of their own, so that gathering them anew moves none (2026-12-27)", () => {
    expect(page).toMatch(/\.faulttable\{[^}]*table-layout:fixed/);
  });

  it("takes a corner from the look, by its name: a key's, a plate's, a panel's (2026-12-27)", () => {
    // Only a line thinner than any corner rounds its own ends.
    const own = values("border-radius").flatMap((corner) => corner.split(/\s+/)).filter((part) => !/^(var\(--corner[\w-]*\)|0|50%|[12]px)$/.test(part));
    expect([...new Set(own)]).toEqual([]);
  });

  it("leaves twelve pixels between what stands one under another (2026-12-27)", () => {
    for (const rule of [/\.stats\{[^}]*margin:12px 0[;}]/, /\.notice\{[^}]*margin:12px 0[;}]/, /\.notice\.in\{[^}]*margin:12px 0 4px[;}]/, /(?:^|\})\s*\.panel \+ \.panel\{margin-top:12px\}/]) {
      expect(page).toMatch(rule);
    }
  });

  it("names a group in one way on every page (2026-12-27)", () => {
    const groups = [...page.matchAll(/([^{}]*tr\.grp[^{}]*)\{([^}]*)\}/g)].filter((found) => /(?:^|;)color:/.test(found[2]));
    expect(groups.map((found) => found[1].trim())).toEqual([".data tr.grp th"]);
  });

  it("gives a live tile's caption the whole of its line: the look's plate would set the value beside it (2026-12-27)", () => {
    expect(look).toMatch(/\.stat \{[^}]*display: grid/);
    expect(page).toMatch(/\.stat\.lvtile\{[^}]*display:block/);
  });

  it("gives every list the room at its end by a rule of its own: Safari 15 knows no registered measure, and the menu lost its margin there (2026-12-28)", () => {
    expect(page).not.toMatch(/@property/);
    const rules = [...page.matchAll(/([^{}]+)\{([^{}]*)\}/g)].map(([, names, body]) => ({ names: names.split(",").map((one) => one.trim()), body }));
    const given = new Set(rules.filter(({ body }) => body.trim() === "--endgap:0px").flatMap(({ names }) => names));
    const asks = rules.filter(({ body }) => body.includes("var(--endgap)")).flatMap(({ names }) => names);
    expect(asks.length).toBeGreaterThan(5);
    expect(asks.filter((name) => !given.has(name))).toEqual([]);
  });

  it("gives the engine from above all the room its panel has: a panel's own parts take only what they need (2026-12-28)", () => {
    expect(page).toMatch(/\.panel > \*\{flex:none/);
    expect(page).toMatch(/\.mfpanel > \.mfplan\{flex:1 1 0/);
  });

  it("gives the tank and its map all the room their panels have as well (2026-12-29)", () => {
    expect(page).toMatch(/\.adpanel > \.adtank,\.adpanel > \.admap\{flex:1 1 0/);
  });

  it("keeps the digital model's ignition in sight: what is wrong with the car scrolls over it, and the panel itself does not (2026-12-29)", () => {
    expect(page).toMatch(/\.mmain > \.mside\.panel:last-child\{overflow:hidden/);
    expect(page).toMatch(/\.mopts\{[^}]*overflow-y:auto/);
  });

  it("keeps two lines for the names of the clutches that learn, so that what to do now stays where it is (2026-12-29)", () => {
    expect(page).toMatch(/\(min-width:1280px\)\{\.gbpanel \+ \.spdo \.spbig\.held\{display:grid;align-content:end;min-height:2\.4em\}\}/);
  });

  it("keeps a list's own head in sight, and not the one of a table inside a row of it (2026-12-27)", () => {
    const stuck = [...page.matchAll(/([^{}]+)\{[^}]*position:sticky/g)].flatMap((found) => found[1].split(",")).map((one) => one.trim());
    expect(stuck.filter((one) => one.includes("thead"))).toEqual([".tablewrap .data > thead th"]);
  });

  it("writes its own colours in one place only", () => {
    const named = page.slice(page.indexOf(":root{--trace"), page.indexOf("}", page.indexOf(":root{--trace")));
    const written = (css: string) => css.match(/#[0-9a-fA-F]{3,8}\b/g) ?? [];
    expect(written(page).filter((colour) => colour !== "#000").length).toBe(written(named).length);
  });
});
