import { describe, expect, it } from "vitest";
import look from "../../../look/look.css?raw";
import page from "../index.html?raw";
import styles from "./styles.css?raw";

/**
 * The application wears one look at a time, and says which to the platform.
 * While the page promised two at once, Windows in its dark mode drew the open
 * lists dark under the application's own dark letters, and they could not be
 * read (a tester, 2026-12-18). What is promised and what is drawn are one
 * thing: the page before the style has come, the night, the day.
 */
describe("the colours the page promises", () => {
  it("are those of the look it wears, and never the computer's own choice", () => {
    expect(page).toContain('<meta name="color-scheme" content="dark" />');
    expect(look.match(/color-scheme: [\w ]+;/g)).toEqual(["color-scheme: dark;", "color-scheme: light;"]);
    expect(`${look}${styles}`).not.toMatch(/prefers-color-scheme/);
    // Paper is white whatever the screen is.
    expect(styles.match(/color-scheme: \w+/g)).toEqual(["color-scheme: light"]);
  });
});
