import { afterEach, describe, expect, it } from "vitest";
import { standAt } from "./scroll";

const HEAD = 40;
const GROUP = 40;
const ROW = 60;
const ROOM = 300;

/** A list 300 high with its names over it and three systems of four rows, drawn as a window would draw it. */
function list(): { box: HTMLElement; rows: HTMLElement[] } {
  const box = document.createElement("div");
  box.className = "tablewrap";
  const system = (at: number) => `<tr class="grp"><th>${at}</th></tr>${"<tr><td></td></tr>".repeat(4)}`;
  box.innerHTML = `<table><thead><tr><th></th></tr></thead><tbody>${[0, 1, 2].map(system).join("")}</tbody></table>`;
  document.body.append(box);
  const place = (element: Element, top: number, height: number, scrolls: boolean) => {
    const rect = () => new DOMRect(0, top - (scrolls ? box.scrollTop : 0), 600, height);
    element.getBoundingClientRect = rect;
    element.getClientRects = () => [rect()] as unknown as DOMRectList;
  };
  let y = HEAD;
  for (const row of box.querySelectorAll("tbody > tr")) {
    const height = row.classList.contains("grp") ? GROUP : ROW;
    place(row, y, height, true);
    y += height;
  }
  place(box, 0, ROOM, false);
  place(box.querySelector("thead") as Element, 0, HEAD, false);
  Object.defineProperty(box, "clientHeight", { value: ROOM });
  Object.defineProperty(box, "scrollHeight", { value: y });
  return { box, rows: [...box.querySelectorAll<HTMLElement>("tbody > tr:not(.grp)")] };
}

afterEach(() => document.body.replaceChildren());

describe("a list opened at one of its rows", () => {
  it("has that row in sight under its names and its system's, the first of a system as any other (2026-12-27)", () => {
    const { box, rows } = list();
    rows.forEach((row, at) => {
      standAt(box, row);
      const { top, bottom } = row.getBoundingClientRect();
      expect([at, top >= HEAD + GROUP, bottom <= ROOM]).toEqual([at, true, true]);
    });
  });
});
