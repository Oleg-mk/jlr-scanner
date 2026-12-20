/**
 * The scroll the three applications share. It was worked out with the owner
 * on ProwlOne DX (2026-12-15 to 2026-12-18) and came to ProwlOne on
 * 2026-12-20:
 *
 * - the wheel gives a push and what it moves glides to rest; where it would
 *   rest near the top of a plate it rests on it, never back over what it has
 *   passed; past either end it stretches, the further the harder, and springs
 *   back;
 * - the wheel moves what is under the pointer: a long table in its own plate,
 *   under its title and the names of its columns, else the page; a spin that
 *   began on one of them stays with it, and one that has come to a table's end
 *   keeps the rest of itself - a new push moves the page;
 * - a table comes to rest with a whole row at its top, whatever moved it, and
 *   its end is a whole row too; while rows lie under its bottom edge, the edge
 *   fades;
 * - a plate that passes under the bar is cut there with its own rounded
 *   corners.
 *
 * Only the wheel and the touchpad are taken, and not on a Mac, whose own
 * scroll is the one this was made after; where the computer is asked for less
 * motion it is left alone as well.
 *
 * And not on a computer that cannot keep up (2026-12-20). The glide is drawn
 * from the window's own thread at every frame and takes some five times the
 * work of the computer's own scroll, which another thread moves; on an old
 * laptop a page moved so was hard to turn. One with four processors or four
 * gigabytes keeps its own wheel from the start; on any other, once half of the
 * frames of a glide come late, the wheel is given back for as long as the
 * window is open. With it goes all that has to be drawn anew at every step:
 * the corners cut under the bar and the edge that fades. A table still rests
 * on a whole row.
 */

/** How fast it closes on its goal, ms: a wheel, a touchpad, the way back from past an end. */
const WHEEL = 120;
const FINE = 55;
const BACK = 150;
/** Without a push for so long, it chooses where to rest, ms. */
const IDLE = 90;
/** From how far a plate's top draws it, and how far a push goes past an end, px. */
const PULL = 90;
const STRETCH = 170;
/** Pushes closer than this are one spin, ms. */
const SPIN = 260;
/** How much of a table's lower edge fades while there is more, px. */
const FADE = 24;
/** A frame that took longer came late, ms; and so many of the last are looked at. */
const LATE = 30;
const LOOKED_AT = 12;
/** So many processors or gigabytes, or fewer, and the glide is not begun. */
const FEW = 4;

export interface GlideOptions {
  /** What scrolls as a whole: the work, or the document in a narrow window. */
  page: () => HTMLElement;
  /** How much of the page's top the pinned bar covers, px. */
  under: () => number;
  /** Long tables that scroll in their own plate. */
  rows: string;
  /** What the page comes to rest on. */
  blocks: string;
  /** Lists and windows that scroll as the computer has them. */
  own: string;
}

const endOf = (box: HTMLElement) => Math.max(0, box.scrollHeight - box.clientHeight);
const shown = (element: Element) => element.getClientRects().length > 0;
const tall = (element: Element | null) => element?.getBoundingClientRect().height ?? 0;

/**
 * Where a push comes to rest: at the end it was drawn past; on a stop that
 * lies the way it goes, near where it would end - never back over what it has
 * passed, never where the push began; else where the push leaves it.
 */
export function restingPlace(
  { from, at, to }: { from: number; at: number; to: number },
  end: number,
  stops: number[],
): number {
  if (to <= 0) return 0;
  if (to >= end) return end;
  const way = Math.sign(to - from) || 1;
  const near = stops.filter(
    (stop) =>
      stop >= 0 &&
      stop <= end &&
      (stop - from) * way > 12 &&
      (stop - at) * way > -4 &&
      Math.abs(stop - to) <= PULL,
  );
  if (near.length === 0) return Math.round(to);
  return near.reduce((best, stop) => (Math.abs(stop - to) < Math.abs(best - to) ? stop : best));
}

/**
 * Where a table in its plate comes to rest: with a whole row under what is
 * pinned over it - the name of the table being read, the names of its columns,
 * the name of the group. Rounded up, so that a row may lose a hair of its own
 * top but never show one of the row before it.
 */
export function rowStops(box: HTMLElement): number[] {
  const top = box.getBoundingClientRect().top - box.scrollTop;
  const at = (element: Element) => element.getBoundingClientRect().top - top;
  const stops = [0];
  let name = 0;
  for (const part of box.querySelectorAll(".rows__name, .rows__item, table")) {
    if (!shown(part)) continue;
    if (part.matches(".rows__name")) {
      name = tall(part);
      continue;
    }
    if (part.matches(".rows__item")) {
      stops.push(at(part));
      continue;
    }
    const pinned = name + tall(part.querySelector("thead"));
    if (name > 0) stops.push(at(part) - name);
    let group = 0;
    for (const row of part.querySelectorAll("tbody > tr")) {
      if (!shown(row)) continue;
      if (!row.matches(".rows__group")) {
        stops.push(at(row) - pinned - group);
        continue;
      }
      // A group's name rests under the name of the group before it too, both
      // whole: the next stop is never further than a row.
      if (group > 0) stops.push(at(row) - pinned - group);
      group = tall(row);
      stops.push(at(row) - pinned);
    }
  }
  return [...new Set(stops.map((stop) => Math.max(0, Math.ceil(stop - 0.05))))].sort((a, b) => a - b);
}

/** Whether a computer is too small for the glide, as far as the browser tells of it. */
export function isSmall(cores: number | undefined, gigabytes: number | undefined): boolean {
  return (cores ?? Infinity) <= FEW || (gigabytes ?? Infinity) <= FEW;
}

/** Whether half or more of the last frames of a glide came late, once there are enough to tell. */
export function cannotKeepUp(frames: number[]): boolean {
  if (frames.length < LOOKED_AT) return false;
  return frames.slice(-LOOKED_AT).filter((took) => took > LATE).length * 2 >= LOOKED_AT;
}

/** Take the wheel of the whole window; the answer gives it back. */
export function startGlide(root: HTMLElement, options: GlideOptions): () => void {
  const still = window.matchMedia("(prefers-reduced-motion: reduce)");
  const onMac = /mac/i.test(navigator.userAgent);
  /** The computer's own scroll moves everything: it is small, or the glide came too slowly. */
  let givenBack = isSmall(
    navigator.hardwareConcurrency,
    (navigator as Navigator & { deviceMemory?: number }).deviceMemory,
  );
  let frames: number[] = [];
  const taken = () => !onMac && !still.matches && !givenBack;
  const state = {
    on: false,
    box: root,
    pos: 0,
    to: 0,
    from: 0,
    put: 0,
    prev: 0,
    run: 0,
    last: 0,
    aimed: false,
    tau: WHEEL,
  };
  /** When something that scrolls as the computer has it was last moved by the wheel. */
  let ownAt = -Infinity;
  let pointerDown = false;
  let later: HTMLElement | null = null;

  const isRows = (box: Element) => box.matches(options.rows);
  const rolls = (box: Element) => /auto|scroll/.test(getComputedStyle(box).overflowY);
  /** The nearest of them around a place that has somewhere to go. */
  const around = (place: Element | null, of: string): HTMLElement | null => {
    for (let box = place?.closest<HTMLElement>(of) ?? null; box !== null; box = box.parentElement?.closest<HTMLElement>(of) ?? null) {
      if (rolls(box) && endOf(box) > 1) return box;
    }
    return null;
  };
  const goes = (box: HTMLElement, dy: number) =>
    dy < 0 ? box.scrollTop > 0.5 : box.scrollTop < endOf(box) - 0.5;

  const blocks = () => [...root.querySelectorAll<HTMLElement>(options.blocks)].filter(shown);
  /** The line under which the page's content stands clear, on the screen. */
  const line = (page: HTMLElement) =>
    (page === document.scrollingElement ? 0 : page.getBoundingClientRect().top) + options.under();
  const stopsOf = (box: HTMLElement) => {
    if (isRows(box)) return rowStops(box);
    const edge = line(box);
    return [0, ...blocks().map((block) => Math.round(block.getBoundingClientRect().top - edge + box.scrollTop))];
  };

  /** A plate passing under the bar is cut there with the radius of its own border. */
  const cut = () => {
    if (givenBack) return;
    const edge = line(options.page());
    for (const block of blocks()) {
      const { top, bottom } = block.getBoundingClientRect();
      const radius = getComputedStyle(block).borderTopLeftRadius;
      const path =
        radius !== "0px" && top < edge - 0.5 && bottom > edge
          ? `inset(${(edge - top).toFixed(1)}px 0 0 0 round ${radius})`
          : "";
      if (block.style.clipPath !== path) block.style.clipPath = path;
    }
  };

  /** While rows lie under a table's lower edge, the edge fades; its bar does not. */
  const fade = (box: HTMLElement) => {
    if (givenBack) return;
    const more = rolls(box) && endOf(box) - box.scrollTop > 1;
    const bar = Math.max(0, box.offsetWidth - box.clientWidth);
    const mask = more
      ? `linear-gradient(#000, #000) right top / ${bar}px 100% no-repeat, linear-gradient(to bottom, #000 calc(100% - ${FADE}px), transparent)`
      : "";
    if (box.dataset.more !== String(more ? bar : "")) {
      box.dataset.more = String(more ? bar : "");
      box.style.mask = mask;
    }
  };

  /** What moves when it is drawn past an end: the rows under their names, the page's sections. */
  const movable = (box: HTMLElement): HTMLElement[] =>
    isRows(box)
      ? [...box.querySelectorAll<HTMLElement>("tbody, .rows__item")]
      : [...(root.querySelector<HTMLElement>("main")?.children ?? [])].filter(
          (child): child is HTMLElement => child instanceof HTMLElement,
        );
  const stretch = (by: number) => {
    const move = Math.abs(by) > 0.2 ? `translateY(${by.toFixed(1)}px)` : "";
    for (const element of movable(state.box)) if (element.style.transform !== move) element.style.transform = move;
  };
  const halt = () => {
    if (!state.on) return;
    stretch(0);
    state.on = false;
  };
  /** What is left of the push goes on as the computer scrolls by itself. */
  const giveBack = () => {
    const { box } = state;
    const to = Math.max(0, Math.min(endOf(box), state.to));
    halt();
    for (const block of blocks()) block.style.clipPath = "";
    for (const rows of root.querySelectorAll<HTMLElement>(options.rows)) {
      rows.style.mask = "";
      delete rows.dataset.more;
    }
    givenBack = true;
    // A listener that may stop the wheel makes every turn wait for this thread.
    window.removeEventListener("wheel", onWheel);
    root.classList.remove("takes-the-wheel");
    box.scrollTo({ top: to, behavior: "smooth" });
  };
  const draw = (end: number) => {
    const at = Math.max(0, Math.min(end, state.pos));
    const over = state.pos - at;
    state.box.scrollTop = at;
    state.put = state.box.scrollTop;
    // Apple's own curve: half the push at first, then less and less.
    const height = state.box.clientHeight;
    stretch(over === 0 ? 0 : -Math.sign(over) * (1 - 1 / ((Math.abs(over) * 0.55) / height + 1)) * height);
  };
  const step = () => {
    if (!state.on) return;
    const now = performance.now();
    frames = [...frames.slice(1 - LOOKED_AT), now - state.prev];
    if (cannotKeepUp(frames)) return giveBack();
    const passed = Math.min(48, Math.max(1, now - state.prev));
    const end = endOf(state.box);
    state.prev = now;
    // Somebody else moved it - a key, the bar at the edge, a jump to a step: it is theirs.
    if (!state.box.isConnected || Math.abs(state.box.scrollTop - state.put) > 2) return halt();
    if (!state.aimed && now - state.last > IDLE) {
      state.aimed = true;
      state.tau = state.pos < 0 || state.pos > end ? BACK : WHEEL;
      state.to = restingPlace({ from: state.from, at: state.pos, to: state.to }, end, stopsOf(state.box));
    }
    state.pos += (state.to - state.pos) * (1 - Math.exp(-passed / state.tau));
    const there = state.aimed && Math.abs(state.to - state.pos) < 0.4;
    if (there) state.pos = state.to;
    draw(end);
    if (there) halt();
    else requestAnimationFrame(step);
  };
  const begin = (box: HTMLElement) => {
    if (state.on && state.box !== box) halt();
    if (state.on) return;
    const at = box.scrollTop;
    Object.assign(state, { on: true, box, pos: at, to: at, from: at, put: at, prev: performance.now(), run: 0, last: 0 });
    requestAnimationFrame(step);
  };
  const push = (box: HTMLElement, dy: number, now: number, fine: boolean) => {
    begin(box);
    const end = endOf(box);
    const way = Math.sign(dy);
    // Turned back on its way, or pushed again after it had chosen where to rest: a new spin, from where it is now.
    if (way !== Math.sign(state.to - state.pos) && Math.abs(state.to - state.pos) > 0.5) {
      state.to = state.pos;
      state.from = state.pos;
      state.run = 0;
    } else if (state.aimed) state.from = state.pos;
    state.run = now - state.last < 140 ? state.run + 1 : 0;
    // A quick spin carries further, as a flick does; half of what is past an end.
    const by = fine ? dy : dy * (1 + Math.min(0.8, state.run * 0.12));
    const past = way > 0 ? Math.max(0, state.to + by - Math.max(end, state.to)) : Math.min(0, state.to + by - Math.min(0, state.to));
    state.to = Math.max(-STRETCH, Math.min(end + STRETCH, state.to + by - past * 0.5));
    state.tau = fine ? FINE : WHEEL;
    state.last = now;
    state.aimed = false;
  };
  const glideTo = (box: HTMLElement, to: number) => {
    if (!taken()) {
      box.scrollTo({ top: to, behavior: givenBack ? "smooth" : "instant" });
      return;
    }
    begin(box);
    Object.assign(state, { to, aimed: true, tau: WHEEL });
  };

  const onWheel = (event: WheelEvent) => {
    if (event.defaultPrevented || event.ctrlKey || event.shiftKey || event.deltaY === 0) return;
    if (Math.abs(event.deltaX) > Math.abs(event.deltaY) || !taken()) return;
    const now = performance.now();
    const dy = event.deltaY * (event.deltaMode === 1 ? 33 : event.deltaMode === 2 ? window.innerHeight : 1);
    const place = event.target instanceof Element ? event.target : root;
    const own = around(place, options.own);
    if (own !== null && goes(own, dy)) {
      ownAt = now;
      return;
    }
    // Under an open window, and beside the menu, the page stands.
    if (place.closest('[role="dialog"], .modal-backdrop, aside') !== null || (own !== null && now - ownAt < SPIN)) {
      if (own !== null) ownAt = now;
      event.preventDefault();
      return;
    }
    const spinning = now - state.last < SPIN;
    const table = around(place, options.rows);
    let box = options.page();
    if (table !== null && !(spinning && state.box === box)) {
      if (goes(table, dy) || (spinning && state.box === table)) box = table;
    }
    event.preventDefault();
    // A wheel turns by notches, a touchpad and a free wheel by small steps that bring their own inertia.
    push(box, dy, now, Math.abs(dy) < 40);
  };

  /** The keys that scroll a page turn the table the focus is in, else the page; an arrow goes by a row. */
  const onKey = (event: KeyboardEvent) => {
    if (state.on && state.pos >= 0 && state.pos <= endOf(state.box)) halt();
    if (event.defaultPrevented || event.ctrlKey || event.altKey || event.metaKey) return;
    const place = event.target instanceof Element ? event.target : root;
    if (place.matches("input, select, textarea") || document.querySelector('[role="dialog"]') !== null) return;
    if (event.key === " " && place.matches("button, summary, label, a")) return;
    if (around(place, options.own) !== null) return;
    const table = around(place, options.rows);
    const box = table ?? options.page();
    const at = box.scrollTop;
    const leaf = Math.max(80, box.clientHeight - 100);
    const by: Record<string, number> = {
      ArrowDown: 60,
      ArrowUp: -60,
      PageDown: leaf,
      PageUp: -leaf,
      " ": event.shiftKey ? -leaf : leaf,
      Home: -Infinity,
      End: Infinity,
    };
    if (!(event.key in by)) return;
    let to = Math.max(0, Math.min(endOf(box), at + by[event.key]));
    if (table !== null && Number.isFinite(by[event.key])) {
      const stops = rowStops(table).filter((stop) => stop <= endOf(table));
      if (event.key === "ArrowDown") to = stops.find((stop) => stop > at + 2) ?? endOf(table);
      else if (event.key === "ArrowUp") to = [...stops].reverse().find((stop) => stop < at - 2) ?? 0;
      else to = [...stops, endOf(table)].reduce((best, stop) => (Math.abs(stop - to) < Math.abs(best - to) ? stop : best), 0);
    }
    event.preventDefault();
    glideTo(box, to);
  };

  /** A table something else moved - its bar, a focus - comes to rest on the nearest whole row. */
  const settle = (box: HTMLElement) => {
    if ((state.on && state.box === box) || !rolls(box)) return;
    const end = endOf(box);
    if (end <= 1) return;
    const at = box.scrollTop;
    const near = [...rowStops(box).filter((stop) => stop <= end), end].reduce((best, stop) =>
      Math.abs(stop - at) < Math.abs(best - at) ? stop : best,
    );
    if (Math.abs(near - at) >= 1) glideTo(box, near);
  };
  const onScroll = (event: Event) => {
    const box = event.target === document ? null : event.target;
    if (box instanceof HTMLElement && isRows(box)) fade(box);
    else if (box === null || box === options.page()) cut();
  };
  const onScrollEnd = (event: Event) => {
    const box = event.target;
    if (!(box instanceof HTMLElement) || !isRows(box)) return;
    if (pointerDown) later = box;
    else settle(box);
  };
  const onDown = () => {
    pointerDown = true;
    if (state.on && state.pos >= 0 && state.pos <= endOf(state.box)) halt();
  };
  const onUp = () => {
    pointerDown = false;
    const box = later;
    later = null;
    if (box !== null) window.setTimeout(() => settle(box), 0);
  };

  /**
   * What the tables need to know of themselves: how much of their plate is not
   * theirs, how high their pinned names are, and what room their end lacks for
   * a whole row at the top.
   */
  const fit = () => {
    const page = options.page();
    const room = `${Math.floor((page === document.scrollingElement ? window.innerHeight : page.clientHeight) - options.under())}px`;
    if (root.style.getPropertyValue("--page-room") !== room) root.style.setProperty("--page-room", room);
    for (const box of root.querySelectorAll<HTMLElement>(options.rows)) {
      if (!shown(box)) continue;
      const set = (element: HTMLElement, name: string, value: string) => {
        if (element.style.getPropertyValue(name) !== value) element.style.setProperty(name, value);
      };
      // What else the plate holds - its title, its words, its keys - has its room first.
      if (box.parentElement !== null) set(box, "--rows-over", `${box.parentElement.offsetHeight - box.offsetHeight}px`);
      // Each table stands under the name written over it, where there is one.
      let over = 0;
      for (const part of box.querySelectorAll<HTMLElement>(".rows__name, table")) {
        if (part.matches(".rows__name")) over = tall(part);
        else {
          set(part, "--rows-name", `${over}px`);
          set(part, "--rows-head", `${tall(part.querySelector("thead"))}px`);
        }
      }
      const had = Number.parseFloat(box.style.getPropertyValue("--rows-end")) || 0;
      const end = box.scrollHeight - had - box.clientHeight;
      let gap = 0;
      if (rolls(box) && end > 1) {
        const stops = rowStops(box);
        if (!stops.some((stop) => Math.abs(stop - end) < 0.5)) {
          const next = stops.find((stop) => stop > end);
          if (next !== undefined) gap = Math.ceil(next - end);
        }
      }
      if (Math.abs(gap - had) >= 1) set(box, "--rows-end", `${gap}px`);
      fade(box);
    }
    cut();
  };
  let asked = 0;
  const refit = () => {
    if (asked === 0) {
      asked = requestAnimationFrame(() => {
        asked = 0;
        fit();
      });
    }
  };
  const sizes = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(refit);
  const watched = new Set<Element>();
  const watch = () => {
    for (const element of [...watched]) {
      if (!element.isConnected) {
        sizes?.unobserve(element);
        watched.delete(element);
      }
    }
    for (const element of [root, options.page(), ...root.querySelectorAll(`${options.rows}, :is(${options.rows}) > *`)]) {
      if (!watched.has(element)) {
        sizes?.observe(element);
        watched.add(element);
      }
    }
    refit();
  };
  const changes = new MutationObserver(watch);
  changes.observe(root, { childList: true, subtree: true });
  watch();
  root.classList.toggle("takes-the-wheel", taken());

  const quiet = { capture: true, passive: true } as const;
  if (!givenBack) window.addEventListener("wheel", onWheel, { passive: false });
  window.addEventListener("keydown", onKey);
  document.addEventListener("scroll", onScroll, quiet);
  document.addEventListener("scrollend", onScrollEnd, quiet);
  window.addEventListener("pointerdown", onDown, quiet);
  window.addEventListener("pointerup", onUp, quiet);
  window.addEventListener("pointercancel", onUp, quiet);
  window.addEventListener("resize", refit);
  return () => {
    halt();
    cancelAnimationFrame(asked);
    changes.disconnect();
    sizes?.disconnect();
    window.removeEventListener("wheel", onWheel);
    window.removeEventListener("keydown", onKey);
    document.removeEventListener("scroll", onScroll, quiet);
    document.removeEventListener("scrollend", onScrollEnd, quiet);
    window.removeEventListener("pointerdown", onDown, quiet);
    window.removeEventListener("pointerup", onUp, quiet);
    window.removeEventListener("pointercancel", onUp, quiet);
    window.removeEventListener("resize", refit);
  };
}
