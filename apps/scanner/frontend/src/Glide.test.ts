import { describe, expect, it } from "vitest";
import { cannotKeepUp, isSmall, restingPlace } from "../../../look/glide";

/** The way a push ends; how it glides there is watched in a real browser. */
describe("where the wheel's push comes to rest", () => {
  const stops = [0, 400, 1000, 1600];

  it("is the top of a plate near the place it was going to", () => {
    expect(restingPlace({ from: 0, at: 60, to: 340 }, 3000, stops)).toBe(400);
    expect(restingPlace({ from: 0, at: 60, to: 470 }, 3000, stops)).toBe(400);
    expect(restingPlace({ from: 1600, at: 1300, to: 1060 }, 3000, stops)).toBe(1000);
  });

  it("is where the push leaves it when no plate begins near", () => {
    expect(restingPlace({ from: 0, at: 60, to: 700.4 }, 3000, stops)).toBe(700);
  });

  it("is never back over what it has passed, nor where the push began", () => {
    expect(restingPlace({ from: 380, at: 450, to: 480 }, 3000, stops)).toBe(480);
    expect(restingPlace({ from: 400, at: 405, to: 460 }, 3000, stops)).toBe(460);
  });

  it("is the end it was drawn past", () => {
    expect(restingPlace({ from: 200, at: 40, to: -50 }, 3000, stops)).toBe(0);
    expect(restingPlace({ from: 2700, at: 2900, to: 3080 }, 3000, stops)).toBe(3000);
  });
});

/** An old laptop moved the page so slowly that a tester gave up (2026-12-20). */
describe("the computer that cannot keep up with the glide", () => {
  const quick = Array<number>(12).fill(17);

  it("is one with four processors or four gigabytes, where the browser tells", () => {
    expect(isSmall(2, 4)).toBe(true);
    expect(isSmall(4, 8)).toBe(true);
    expect(isSmall(8, 4)).toBe(true);
    expect(isSmall(8, 8)).toBe(false);
    // Nothing told is no reason to think so.
    expect(isSmall(undefined, undefined)).toBe(false);
  });

  it("is one where half of the last frames came late", () => {
    expect(cannotKeepUp(quick)).toBe(false);
    expect(cannotKeepUp([...quick.slice(6), 34, 33, 50, 34, 41, 33])).toBe(true);
    // What was slow before counts no more once it is quick again.
    expect(cannotKeepUp([...Array<number>(12).fill(60), ...quick])).toBe(false);
  });

  it("is not told from a few frames, nor from one that stood still", () => {
    expect(cannotKeepUp([90, 90, 90])).toBe(false);
    expect(cannotKeepUp([...quick.slice(2), 400, 60])).toBe(false);
  });
});
