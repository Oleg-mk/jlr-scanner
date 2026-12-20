import { fireEvent } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { startFrame } from "../../../look/frame";

const by = () => document.documentElement.dataset.by;

/** What is drawn then is watched in a real browser; this is what the page says of itself. */
describe("the gold frame", () => {
  it("is for the keyboard: a click puts it away, and Tab brings it back", () => {
    const stop = startFrame();
    expect(by()).toBeUndefined();
    fireEvent.pointerDown(document.body);
    expect(by()).toBe("pointer");
    fireEvent.keyDown(document.body, { key: "Tab" });
    expect(by()).toBeUndefined();
    stop();
  });

  it("does not come back while one types in the field that was clicked", () => {
    const stop = startFrame();
    fireEvent.pointerDown(document.body);
    for (const key of ["S", "ArrowDown", "Enter", "Escape"]) fireEvent.keyDown(document.body, { key });
    expect(by()).toBe("pointer");
    stop();
    expect(by()).toBeUndefined();
  });
});
