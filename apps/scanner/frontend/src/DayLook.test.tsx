import { fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { putOn, storedLook } from "../../../look/day";
import { DaySwitch } from "./components/DaySwitch";

const worn = () => document.documentElement.dataset.look ?? "night";
const sun = () => screen.getByRole("button", { name: "Day look, for bright light" });

describe("the day look", () => {
  beforeEach(() => {
    window.localStorage.clear();
    putOn("night");
  });
  afterEach(() => vi.restoreAllMocks());

  it("is off at a first start, and whatever else is stored is the night", () => {
    expect(storedLook()).toBe("night");
    window.localStorage.setItem("prowlone.look", "evening");
    expect(storedLook()).toBe("night");
  });

  it("is put on and off by its switch, and stays chosen", () => {
    const { unmount } = render(<DaySwitch />);
    expect(sun()).toHaveAttribute("aria-pressed", "false");
    fireEvent.click(sun());
    expect(sun()).toHaveAttribute("aria-pressed", "true");
    expect([worn(), storedLook()]).toEqual(["day", "day"]);

    // The next start: the switch stands as it was left.
    unmount();
    render(<DaySwitch />);
    expect(sun()).toHaveAttribute("aria-pressed", "true");
    fireEvent.click(sun());
    expect(sun()).toHaveAttribute("aria-pressed", "false");
    expect([worn(), storedLook()]).toEqual(["night", "night"]);
  });

  it("is worn also where nothing can be remembered", () => {
    vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
      throw new Error("no room");
    });
    vi.spyOn(Storage.prototype, "getItem").mockImplementation(() => {
      throw new Error("not allowed");
    });
    expect(storedLook()).toBe("night");
    render(<DaySwitch />);
    fireEvent.click(sun());
    expect(worn()).toBe("day");
    expect(sun()).toHaveAttribute("aria-pressed", "true");
  });

  it("fades in where the browser can, as one change of the whole page", () => {
    const fade = vi.fn((change: () => void) => change());
    Object.assign(document, { startViewTransition: fade });
    const asked = vi.fn((question: string) => ({ matches: false, media: question }));
    vi.stubGlobal("matchMedia", asked);
    render(<DaySwitch />);
    fireEvent.click(sun());
    expect(fade).toHaveBeenCalledTimes(1);
    expect(worn()).toBe("day");
    Reflect.deleteProperty(document, "startViewTransition");
    vi.unstubAllGlobals();
  });
});
