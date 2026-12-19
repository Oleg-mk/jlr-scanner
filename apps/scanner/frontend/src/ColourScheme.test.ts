import { describe, expect, it } from "vitest";
import page from "../index.html?raw";
import styles from "./styles.css?raw";

/**
 * The application has one face, a light one, and says so to the platform.
 * While the page promised a dark one as well, Windows in its dark mode drew
 * the open lists dark, and the application's own dark letters on them could
 * not be read (a tester, 2026-12-18).
 */
describe("the colours the page promises", () => {
  it("are the light ones alone", () => {
    expect(page).toContain('<meta name="color-scheme" content="light" />');
    expect(styles).not.toMatch(/color-scheme|prefers-color-scheme/);
  });
});
