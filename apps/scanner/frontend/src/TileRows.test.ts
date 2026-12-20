import { describe, expect, it } from "vitest";
import { tileRows } from "./tileRows";

describe("the tiles under the instruments", () => {
  it("fill the width, however many there are", () => {
    expect(tileRows(0, 4)).toEqual([]);
    expect(tileRows(1, 4)).toEqual([1]);
    expect(tileRows(2, 4)).toEqual([2, 2]);
    expect(tileRows(4, 4)).toEqual([4, 4, 4, 4]);
  });

  it("go into even rows when they do not fit in one, and leave no hole", () => {
    expect(tileRows(5, 4)).toEqual([3, 3, 3, 2, 2]);
    expect(tileRows(7, 6)).toEqual([4, 4, 4, 4, 3, 3, 3]);
    for (let count = 1; count <= 16; count += 1) {
      for (const most of [2, 4, 6]) {
        const sizes = tileRows(count, most);
        expect(sizes).toHaveLength(count);
        expect(Math.max(...sizes)).toBeLessThanOrEqual(most);
        // Each row is whole: a row of three is said three times.
        for (let at = 0; at < count; at += sizes[at]) {
          expect(sizes.slice(at, at + sizes[at])).toEqual(Array(sizes[at]).fill(sizes[at]));
        }
      }
    }
  });
});
