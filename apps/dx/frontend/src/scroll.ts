/**
 * The scroll of ProwlOne DX as the owner accepted it (2026-12-15 to
 * 2026-12-20). ProwlOne has its logic in `apps/look/glide.ts`; here the page
 * itself stands in a large window and only its sections move, so the wheel has
 * other places to go: over a panel it turns that panel's section, over the
 * page's head and its tiles the main one, and in the menu, the lists and a
 * window the computer scrolls by itself.
 *
 * The wheel gives a push and the section glides to rest, on a whole row; past
 * an end it stretches and springs back; while rows lie under a list's lower
 * edge the edge fades. A computer that cannot keep up with the glide keeps its
 * own wheel, and with the glide goes all that has to be drawn anew at every
 * step.
 */

/** How fast it closes on its goal, ms: a wheel, a touchpad, the way back. */
const GLIDE = 120;
const FINE = 55;
const BACK = 150;
/** Without a push for so long it chooses where to rest, ms; from how far a stop draws it, and how far a push goes past an end, px. */
const IDLE = 90;
const PULL = 90;
const STRETCH = 170;
/** Pushes closer than this are one spin, ms. */
const SPIN = 260;
/** A frame that took longer came late, ms; how many of the last are looked at; so few processors or gigabytes and the glide is not begun. */
const LATE = 30;
const LOOKED_AT = 12;
const FEW = 4;
/** How much of a list's lower edge fades, px. */
const FADE = 24;

const BIG = ".panel > .tablewrap, .panel > .net, .panel > .strips, #lvmain";
const PLAIN =
  ".sidemid, .picklist, .mlist, .mopts, .lvlist, .lvsay, .dialog, .paperbody, .rtsplit > .panel:last-child, .netsplit > .panel:last-child, .crsplit > .crpanel, .faultlist > .scroll";
const LISTS =
  ".sidemid, .picklist, .mlist, .mopts, .lvlist, .faultlist > .scroll, .panel > .tablewrap, .panel > .net, .panel > .strips, #lvmain";
const BODIES = ".panel > .tablewrap, .panel > .net, .panel > .strips, #lvmain, .faultlist > .scroll";
const SNAP_AT =
  ".navlabel, .nav button, .pickmake > .eyebrow, .pickmodel, .pickopt, .picknone, .mlist > .eyebrow, .mcar, .mopts > *, .lvlist > *, .faultlist > .scroll > *";
const CUT = ".screen.visible :is(.panel, .stat, .vehicle, .car, .tile, .cluster):not(.cluster *)";
const BLOCKS = ".screen.visible :is(.hero, .stats, .cluster, .tiles, .panel, .notice):not(.panel *, .cluster *)";

type Box = HTMLElement | null;

export interface Scroll {
  /**
   * After each drawing: the tiles, the corners, the ends of the lists. Another
   * `place` - a page, a car - begins at its top; `keepFigures` where the words
   * of the tiles change while the check runs.
   */
  fit(place: string, keepFigures: boolean): void;
  stop(): void;
}

const all = (selector: string, root: ParentNode = document): HTMLElement[] => [...root.querySelectorAll<HTMLElement>(selector)];
const shown = (element: Element) => element.getClientRects().length > 0;
const tall = (element: Element | null) => element?.getBoundingClientRect().height ?? 0;
const pixels = (value: string) => Number.parseFloat(value) || 0;
const endOf = (box: Box) =>
  Math.max(
    0,
    box === null
      ? document.documentElement.scrollHeight - window.innerHeight
      : box.scrollHeight - box.clientHeight,
  );

/** Where a section rests, each stop with the line under which its rows stand clear. */
interface Stop {
  y: number;
  at: number;
}

/**
 * A table rests with a whole row under its pinned names; the drawing of the
 * network and the overview's lines on a lane, or on a row of its blocks under
 * the lane's name. Rounded up: what a stop cuts is a hair of a row's own
 * padding, never one of the row before it.
 */
function stopsOf(box: HTMLElement): Stop[] {
  const top = box.getBoundingClientRect().top - box.scrollTop;
  const at = (element: Element) => element.getBoundingClientRect().top - top;
  const found: Stop[] = [{ y: 0, at: 0 }];
  /** A table's rows, under its pinned names and under the name of their group. */
  const rows = (table: Element, head: number) => {
    let group = 0;
    for (const row of all("tbody > tr", table)) {
      if (!shown(row)) continue;
      const isName = row.classList.contains("grp");
      if (!isName || group) found.push({ y: at(row) - head - group, at: at(row) });
      if (!isName) continue;
      group = tall(row);
      found.push({ y: at(row) - head, at: at(row) });
    }
  };
  if (box.matches(".tablewrap")) {
    rows(box, tall(box.querySelector("thead")));
  } else if (box.matches(".net, .strips")) {
    const lanes = [...box.children].filter(shown);
    lanes.forEach((lane, index) => {
      const name = tall(lane.querySelector(":scope > .lbl"));
      found.push({ y: at(lane), at: at(lane) + name });
      for (const node of all(".node", lane)) if (shown(node)) found.push({ y: at(node) - name, at: at(node) });
      // Its name alone at the top, its blocks gone under it and the next lane whole below.
      if (name && index < lanes.length - 1) found.push({ y: at(lane) + tall(lane) - name, at: at(lane) + tall(lane) });
    });
  } else {
    for (const part of box.children) {
      if (!shown(part)) continue;
      const head = tall(part.querySelector(":scope > .panelhead")) + tall(part.querySelector("thead"));
      found.push({ y: at(part), at: at(part) });
      rows(part, head);
    }
  }
  const by = new Map<number, Stop>();
  for (const stop of found) {
    const y = Math.max(0, Math.ceil(stop.y - 0.05));
    if (stop.y > -1 && !by.has(y)) by.set(y, { y, at: stop.at });
  }
  return [...by.values()].sort((a, b) => a.y - b.y);
}

/**
 * What stays over a page that scrolls as a whole: the bar with its plates and, on a page a key led to, the page's name
 * with the way back. `name` is where that one stops, `line` where the page comes clear of all of it.
 */
function pinned(): { name: number; line: number; led: boolean } | null {
  const bar = document.querySelector(".plates") ?? document.querySelector(".top");
  if (bar === null) return null;
  const name = bar.getBoundingClientRect().bottom + 12;
  const head = document.querySelector<HTMLElement>(".screen.visible > .head.led");
  const led = head !== null && getComputedStyle(head).position === "sticky";
  return { name, line: led ? name + head.offsetHeight + 12 : name, led };
}

/**
 * A list stands so that one of its rows is in sight with what is open under it, and at its top where both are in sight
 * there: in its own scroll, or in the page's where that scrolls as a whole and a key led to it.
 */
export function standAt(box: HTMLElement, row: HTMLElement): void {
  const own = endOf(box) > 1;
  const over = pinned();
  if (!own && over?.led !== true) return;
  const next = row.nextElementSibling;
  const last = next?.classList.contains("explain") ? next : row;
  const from = own ? box.getBoundingClientRect().top - box.scrollTop : -window.scrollY;
  const room = own ? box.clientHeight : window.innerHeight;
  const top = row.getBoundingClientRect().top - from;
  const past = last.getBoundingClientRect().bottom - from - room;
  // Never so far that the row itself goes under what is pinned over it; the first of a system rests with that one's name.
  const stops = own ? stopsOf(box) : [];
  const line = over?.line ?? 0;
  const most = own ? (stops.filter((stop) => stop.at < top + 1).at(-1)?.y ?? 0) : top - line - 12;
  const to = past <= 0 ? 0 : Math.min(most, past + room / 3);
  if (own) {
    box.scrollTop = stops.reduce((near, { y }) => (y <= most && Math.abs(y - to) < Math.abs(near - to) ? y : near), 0);
    return;
  }
  // The details beside the list keep their title in sight: at the list's end they would go up with it.
  const split = box.closest(".split");
  const beside = split?.lastElementChild;
  const held = split && beside ? split.getBoundingClientRect().bottom - from - beside.getBoundingClientRect().height - line : to;
  window.scrollTo(0, Math.min(to, held));
}

/** What a press came to, where that lies under the window's edge: the page goes up just so far that all of it is seen. */
export function bringUp(place: HTMLElement): void {
  const under = place.getBoundingClientRect().bottom - window.innerHeight;
  if (under > 0) window.scrollBy({ top: under + 12, behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth" });
}

/** The stops of a list the computer scrolls, as its styles snap it. */
function rowsOf(box: HTMLElement): number[] {
  if (box.matches(BIG)) return stopsOf(box).map((stop) => stop.y);
  const top = box.getBoundingClientRect().top - box.scrollTop;
  return [
    0,
    ...all(SNAP_AT, box)
      .filter((row) => shown(row) && row.parentElement?.closest(LISTS) === box)
      .map((row) => Math.round(row.getBoundingClientRect().top - top - pixels(getComputedStyle(row).scrollMarginTop))),
  ];
}

/**
 * How a page stands when one of its keys leads away from it: how far it and its lists are scrolled, and which key was
 * pressed. What comes back stands the page so again once it is drawn anew.
 */
export function standing(root: HTMLElement): () => void {
  const boxes = () => all(`.screen :is(${BIG}, ${PLAIN})`, root);
  const keys = () => all(".screen button", root);
  const top = window.scrollY;
  const tops = boxes().map((box) => box.scrollTop);
  const pressed = keys().findIndex((key) => key === document.activeElement);
  return () => {
    window.scrollTo(0, top);
    boxes().forEach((box, at) => {
      box.scrollTop = tops[at] ?? 0;
    });
    (keys()[pressed] ?? root.querySelector<HTMLElement>(".screen h2"))?.focus({ preventScroll: true });
  };
}

export function startScroll(root: HTMLElement): Scroll {
  if (typeof window.matchMedia !== "function") return { fit: () => undefined, stop: () => undefined };
  const stands = window.matchMedia("screen and (min-width:1280px) and (min-height:768px)");
  const still = window.matchMedia("(prefers-reduced-motion: reduce)");
  const memory = (navigator as Navigator & { deviceMemory?: number }).deviceMemory ?? Infinity;
  let givenBack = (navigator.hardwareConcurrency || Infinity) <= FEW || memory <= FEW;
  let frames: number[] = [];
  const glide = { on: false, box: null as Box, pos: 0, to: 0, from: 0, put: 0, last: 0, prev: 0, run: 0, tau: GLIDE, aimed: false };
  let listAt = 0;
  let down = false;
  let later: Box = null;
  let under = 100;
  let seen: string | null = null;
  const faded = new WeakMap<HTMLElement, number>();

  const windowOpen = () => document.querySelector(".overlay.open") !== null;
  const around = (place: Element | null, of: string): Box => {
    for (let box = place?.closest<HTMLElement>(of) ?? null; box !== null; box = box.parentElement?.closest<HTMLElement>(of) ?? null) {
      if (endOf(box) > 1) return box;
    }
    return null;
  };
  const ownOf = (panel: Element): Box => all(BIG, panel).find((box) => endOf(box) > 1) ?? null;
  const main = (): Box => all(`.screen.visible :is(${BIG})`).find((box) => endOf(box) > 1) ?? null;
  const at = () => glide.box?.scrollTop ?? window.scrollY;

  // ---------------------------------------------------------------- what is drawn at every step

  const clip = (element: HTMLElement, by: number) => {
    const path = by > 0 && !givenBack ? `inset(${by.toFixed(1)}px 0 0 0 round ${getComputedStyle(element).borderTopLeftRadius})` : "";
    if (element.style.clipPath !== path) element.style.clipPath = path;
  };
  /** A panel passing under the pinned bar and plates is cut 12 px below them, with the radius of its own border. */
  const cut = () => {
    const over = pinned();
    if (over === null) return;
    const { line } = over;
    document.documentElement.style.setProperty("--headat", `${Math.round(over.name)}px`);
    document.documentElement.style.setProperty("--under", `${Math.round(line)}px`);
    under = Math.round(line);
    for (const element of all(CUT)) {
      const { top, bottom } = element.getBoundingClientRect();
      clip(element, top < line && bottom > line ? line - top : 0);
    }
    for (const box of all(".screen.visible .panel > .tablewrap")) {
      const head = box.querySelector<HTMLElement>("thead");
      if (head) box.style.setProperty("--thh", `${head.offsetHeight}px`);
    }
  };
  const fade = (box: HTMLElement, rolls: boolean) => {
    const more = rolls && !givenBack && endOf(box) - box.scrollTop > 1;
    const bar = Math.max(0, box.offsetWidth - box.clientWidth - box.clientLeft * 2);
    const key = more ? bar : -1;
    if (faded.get(box) === key) return;
    faded.set(box, key);
    box.style.mask = more
      ? `linear-gradient(#000,#000) right top / ${bar}px 100% no-repeat, linear-gradient(to bottom, #000 calc(100% - ${FADE}px), transparent)`
      : "";
  };

  // ---------------------------------------------------------------- the glide

  const movable = (box: Box): HTMLElement[] =>
    box === null
      ? all(".workspace")
      : box.matches(".tablewrap")
        ? all("tbody, :scope > .notice", box)
        : [...box.children].filter((child): child is HTMLElement => child instanceof HTMLElement);
  const stretch = (by: number) => {
    const move = Math.abs(by) > 0.2 ? `translateY(${by.toFixed(1)}px)` : "";
    for (const element of movable(glide.box)) {
      if (element.style.transform === move) continue;
      element.style.transform = move;
      if (glide.box === null) cut();
    }
  };
  const halt = () => {
    if (!glide.on) return;
    stretch(0);
    glide.on = false;
  };
  const draw = (end: number) => {
    const to = Math.max(0, Math.min(end, glide.pos));
    const over = glide.pos - to;
    if (glide.box === null) window.scrollTo(0, to);
    else glide.box.scrollTop = to;
    glide.put = at();
    const height = glide.box?.clientHeight ?? window.innerHeight;
    stretch(over === 0 ? 0 : -Math.sign(over) * (1 - 1 / ((Math.abs(over) * 0.55) / height + 1)) * height);
  };
  /** Where it comes to rest: at an end it was drawn past; on a stop that lies the way it goes; else where the push leaves it. */
  const aim = (end: number): number => {
    if (glide.to <= 0) return 0;
    if (glide.to >= end) return end;
    const way = Math.sign(glide.to - glide.from) || 1;
    const edges =
      glide.box !== null
        ? stopsOf(glide.box).map((stop) => stop.y)
        : [
            0,
            end,
            ...all(BLOCKS)
              .filter((block) => getComputedStyle(block).position !== "sticky")
              .map((block) => Math.round(block.getBoundingClientRect().top + window.scrollY - under)),
          ];
    const near = edges.filter(
      (y) => y >= 0 && y <= end && (y - glide.from) * way > 12 && (y - glide.pos) * way > -4 && Math.abs(y - glide.to) <= PULL,
    );
    return near.length === 0 ? Math.round(glide.to) : near.reduce((a, b) => (Math.abs(b - glide.to) < Math.abs(a - glide.to) ? b : a));
  };
  /** The glide came too slowly: the rest goes as the computer scrolls by itself, and so does all that follows. */
  const giveBack = () => {
    const { box } = glide;
    const to = Math.max(0, Math.min(endOf(box), glide.to));
    halt();
    givenBack = true;
    for (const element of all(CUT)) element.style.clipPath = "";
    for (const list of all(LISTS)) fade(list, true);
    window.removeEventListener("wheel", onWheel);
    window.addEventListener("wheel", onWheelBeside, { passive: true });
    (box ?? window).scrollTo({ top: to, behavior: "smooth" });
  };
  const step = () => {
    if (!glide.on) return;
    const now = performance.now();
    const passed = Math.min(48, Math.max(1, now - glide.prev));
    const end = endOf(glide.box);
    frames = [...frames.slice(1 - LOOKED_AT), now - glide.prev];
    if (frames.length === LOOKED_AT && frames.filter((took) => took > LATE).length * 2 >= LOOKED_AT) return giveBack();
    glide.prev = now;
    // Somebody else moved it - a key, the bar at the edge, another page: it is theirs.
    if (glide.box?.isConnected === false || Math.abs(at() - glide.put) > 2) return halt();
    if (!glide.aimed && now - glide.last > IDLE) {
      glide.aimed = true;
      glide.tau = glide.pos < 0 || glide.pos > end ? BACK : GLIDE;
      glide.to = aim(end);
    }
    glide.pos += (glide.to - glide.pos) * (1 - Math.exp(-passed / glide.tau));
    const there = glide.aimed && Math.abs(glide.to - glide.pos) < 0.4;
    if (there) glide.pos = glide.to;
    draw(end);
    if (there) halt();
    else requestAnimationFrame(step);
  };
  const begin = (box: Box) => {
    if (glide.on && glide.box !== box) halt();
    if (glide.on) return;
    Object.assign(glide, { on: true, box });
    const from = at();
    Object.assign(glide, { pos: from, to: from, from, put: from, prev: performance.now(), run: 0, last: 0 });
    requestAnimationFrame(step);
  };
  const push = (box: Box, dy: number, now: number, fine: boolean) => {
    begin(box);
    const end = endOf(box);
    const way = Math.sign(dy);
    // Turned back on its way, or pushed again after it had chosen where to rest: a new spin, from where it is now.
    if (way !== Math.sign(glide.to - glide.pos) && Math.abs(glide.to - glide.pos) > 0.5) {
      Object.assign(glide, { to: glide.pos, from: glide.pos, run: 0 });
    } else if (glide.aimed) glide.from = glide.pos;
    glide.run = now - glide.last < 140 ? glide.run + 1 : 0;
    // A quick spin carries further, as a flick does; half of what is past an end.
    const by = fine ? dy : dy * (1 + Math.min(0.8, glide.run * 0.12));
    const past =
      way > 0 ? Math.max(0, glide.to + by - Math.max(end, glide.to)) : Math.min(0, glide.to + by - Math.min(0, glide.to));
    glide.to = Math.max(-STRETCH, Math.min(end + STRETCH, glide.to + by - past * 0.5));
    Object.assign(glide, { tau: fine ? FINE : GLIDE, last: now, aimed: false });
  };
  const glideTo = (box: HTMLElement, to: number) => {
    if (givenBack || still.matches) {
      box.scrollTo({ top: to, behavior: still.matches ? "auto" : "smooth" });
      return;
    }
    begin(box);
    Object.assign(glide, { to, aimed: true, tau: GLIDE });
  };

  /** A section something else moved rests on the nearest stop, and one that holds the focus keeps it whole in sight. */
  const settle = (box: HTMLElement, held?: Element) => {
    if (!stands.matches || (glide.on && glide.box === box)) return;
    const end = endOf(box);
    if (end <= 1) return;
    const stops = stopsOf(box);
    const y = box.scrollTop;
    const height = box.clientHeight;
    if (stops.some((stop) => Math.abs(stop.y - y) < 0.5)) return;
    const active = document.activeElement;
    let kept: { top: number; bottom: number } | null = null;
    const focus = held ?? (active !== null && active !== box && box.contains(active) ? active : null);
    if (focus !== null) {
      const { top, bottom } = focus.getBoundingClientRect();
      const from = box.getBoundingClientRect().top - y;
      kept = { top: top - from, bottom: bottom - from };
      if (held === undefined && (kept.bottom <= y || kept.top >= y + height)) kept = null;
    }
    const fits = (stop: Stop) =>
      kept === null ||
      kept.bottom - kept.top > height - (stop.at - stop.y) ||
      (kept.top >= stop.at - 1 && kept.bottom <= stop.y + height + 1);
    const near = stops.filter((stop) => stop.y <= end + 1).sort((a, b) => Math.abs(a.y - y) - Math.abs(b.y - y));
    const to = Math.min(end, (near.find(fits) ?? near[0]).y);
    if (Math.abs(to - y) >= 1) glideTo(box, to);
  };

  // ---------------------------------------------------------------- the wheel

  const distance = (event: WheelEvent) =>
    event.deltaY * (event.deltaMode === 1 ? 33 : event.deltaMode === 2 ? window.innerHeight : 1);
  function onWheel(event: WheelEvent) {
    if (event.defaultPrevented || event.ctrlKey || event.shiftKey || event.deltaY === 0) return;
    if (Math.abs(event.deltaX) > Math.abs(event.deltaY) || still.matches) return;
    const now = performance.now();
    const dy = distance(event);
    const place = event.target instanceof Element ? event.target : root;
    const plain = around(place, PLAIN);
    const side = place.closest(".side");
    const beside = side !== null && getComputedStyle(side).position === "sticky";
    if (plain !== null && (dy < 0 ? plain.scrollTop > 0.5 : plain.scrollTop < endOf(plain) - 0.5)) {
      listAt = now;
      return;
    }
    if (windowOpen() || beside || (plain !== null && (stands.matches || now - listAt < SPIN))) {
      if (plain !== null) listAt = now;
      event.preventDefault();
      return;
    }
    let box: Box = null;
    if (stands.matches) {
      const panel = place.closest(".panel");
      box = around(place, BIG) ?? (panel ? ownOf(panel) : main());
      if (box === null) return;
    }
    event.preventDefault();
    // A wheel turns by notches, a touchpad and a free wheel by small steps that bring their own inertia.
    const notches = (event as WheelEvent & { wheelDeltaY?: number }).wheelDeltaY ?? 0;
    push(box, dy, now, Math.abs(notches) % 120 !== 0 || Math.abs(dy) < 40);
  }
  /** What the computer's own wheel does not know: over a panel's title it is that panel's, over the page's head the main section's. */
  function onWheelBeside(event: WheelEvent) {
    if (event.defaultPrevented || event.ctrlKey || event.shiftKey || event.deltaY === 0 || !stands.matches || windowOpen()) return;
    const place = event.target instanceof Element ? event.target : root;
    if (place.closest(".side") !== null || around(place, `${PLAIN}, ${BIG}`) !== null) return;
    const panel = place.closest(".panel");
    (panel ? ownOf(panel) : main())?.scrollBy({ top: distance(event), behavior: "smooth" });
  }

  // ---------------------------------------------------------------- the keys, the bar, the focus

  const onKey = (event: KeyboardEvent) => {
    if (!stands.matches || event.defaultPrevented || event.ctrlKey || event.altKey || event.metaKey) return;
    if (windowOpen() || document.querySelector(".picker") !== null) return;
    const place = event.target instanceof Element ? event.target : root;
    const box =
      around(place, `${PLAIN}, ${BIG}`) ?? main() ?? around(document.querySelector(".screen.visible .faultlist > .scroll"), PLAIN);
    if (box === null || (box.matches(PLAIN) && box.contains(place)) || place.matches("input, select, textarea")) return;
    if (event.key === " " && place.matches("button, label")) return;
    const leaf = Math.max(80, box.clientHeight - 100);
    const y = box.scrollTop;
    const by: Record<string, number> = {
      ArrowDown: 60,
      ArrowUp: -60,
      PageDown: leaf,
      PageUp: -leaf,
      " ": event.shiftKey ? -leaf : leaf,
    };
    let to = event.key === "Home" ? 0 : event.key === "End" ? endOf(box) : event.key in by ? y + by[event.key] : null;
    if (to === null) return;
    const rows = box.matches(BIG) && event.key in by ? stopsOf(box).map((stop) => stop.y) : [];
    if (rows.length > 0) {
      const asked = to;
      if (event.key === "ArrowDown") to = Math.min(...rows.filter((row) => row > y + 2), endOf(box));
      else if (event.key === "ArrowUp") to = Math.max(0, ...rows.filter((row) => row < y - 2));
      else to = rows.reduce((a, b) => (Math.abs(b - asked) < Math.abs(a - asked) ? b : a), endOf(box));
    }
    event.preventDefault();
    box.scrollTo({ top: to, behavior: still.matches ? "auto" : "smooth" });
  };
  const onTouch = () => {
    if (glide.on && glide.pos >= 0 && glide.pos <= endOf(glide.box)) halt();
  };
  const onDown = () => {
    down = true;
  };
  const onUp = () => {
    down = false;
    const box = later;
    later = null;
    if (box !== null) window.setTimeout(() => settle(box), 0);
  };
  const onScroll = (event: Event) => {
    if (event.target instanceof HTMLElement && event.target.matches(LISTS)) fade(event.target, true);
    else if (event.target === document) cut();
  };
  const onScrollEnd = (event: Event) => {
    const box = event.target;
    if (!(box instanceof HTMLElement) || !stands.matches || !box.matches(BIG) || (glide.on && glide.box === box)) return;
    if (down) later = box;
    else settle(box);
  };

  // ---------------------------------------------------------------- after each drawing

  /**
   * A row of tiles where a caption breaks for want of room steps down a size, the whole row alike; one whose words change
   * while it is looked at (`steady`), or that shares its place with another view's (`paired`), has its room kept by the page.
   */
  const fitTiles = (keepFigures: boolean) => {
    const breaks = (row: HTMLElement, part: string) => all(`.stat > ${part}`, row).some((element) => element.offsetHeight > 20);
    for (const row of all(".screen.visible .stats:not(.steady, .paired)")) {
      row.classList.remove("snug");
      const short = breaks(row, ".eyebrow");
      const height = row.offsetHeight;
      if (!short && (keepFigures || !breaks(row, "small"))) continue;
      row.classList.add("snug");
      if (!short && row.offsetHeight >= height) row.classList.remove("snug");
    }
  };
  /** Another page or another car begins at its top, or at the row already open or chosen on it; the menu keeps the open page in sight. */
  const toTheTop = (place: string) => {
    if (place === seen) return;
    seen = place;
    window.scrollTo(0, 0);
    for (const box of all(`.screen.visible :is(${BODIES})`)) {
      box.scrollTop = 0;
      const row = box.querySelector<HTMLElement>("tr.open") ?? box.querySelector<HTMLElement>("tr.sel");
      if (row !== null) standAt(box, row);
    }
    const middle = document.querySelector<HTMLElement>(".sidemid");
    const open = middle?.querySelector(".nav [aria-current]");
    if (!middle || !open) return;
    const row = open.getBoundingClientRect();
    const zone = middle.getBoundingClientRect();
    const need =
      row.bottom > zone.bottom - 8
        ? middle.scrollTop + row.bottom - zone.bottom + 8
        : row.top < zone.top + 8
          ? middle.scrollTop + row.top - zone.top - 8
          : null;
    if (need === null) return;
    const rows = rowsOf(middle);
    middle.scrollTop =
      need > middle.scrollTop
        ? Math.min(endOf(middle), ...rows.filter((y) => y >= need - 1))
        : Math.max(0, ...rows.filter((y) => y <= need + 1));
  };
  /** Every list's end is a stop as well: what it lacks for one is added under its last row. */
  const fitRows = () => {
    for (const box of all(LISTS)) {
      if (!shown(box)) continue;
      const had = pixels(box.style.getPropertyValue("--endgap"));
      const rolls = /auto|scroll/.test(getComputedStyle(box).overflowY);
      const end = box.scrollHeight - had - box.clientHeight;
      let gap = 0;
      if (rolls && end > 1) {
        const rows = rowsOf(box);
        if (!rows.some((y) => Math.abs(y - end) < 0.5)) {
          const next = Math.min(...rows.filter((y) => y > end));
          if (Number.isFinite(next)) gap = Math.ceil(next - end);
        }
      }
      if (Math.abs(gap - had) >= 1) {
        if (gap > 0) box.style.setProperty("--endgap", `${gap}px`);
        else box.style.removeProperty("--endgap");
      }
      fade(box, rolls);
      if (rolls && box.matches(BIG)) {
        if (down) later = box;
        else settle(box);
      }
    }
  };
  /**
   * On a page that stands, the instrument panel and the parameters under it are as tall together as
   * «Додати параметри» beside them, and both grow in proportion: the dials by what the panel gains (never
   * wider than a third of it), the parameters' plate by the rest, in whole pixels (the owner, 2026-12-18).
   * Measured again only when its shape changes - not at every reading.
   */
  let liveShape = "";
  const fitLive = () => {
    const main = document.querySelector<HTMLElement>("#live.visible #lvmain");
    // With a code's own values there are no dials: their tiles stand over both columns (2026-12-31).
    const panel = document.getElementById("lvtiles");
    const pick = document.getElementById("lvpick");
    if (main === null || pick === null) {
      liveShape = "";
      return;
    }
    // The parameters' column names stand under their section's title.
    const heads = main.querySelectorAll<HTMLElement>(":scope > .panel > .panelhead");
    const title = heads[heads.length - 1];
    if (title !== undefined) main.style.setProperty("--lvh", `${title.offsetHeight}px`);
    const shape = [
      window.innerWidth,
      window.innerHeight,
      stands.matches,
      main.querySelectorAll("tr").length,
      main.querySelectorAll(".lane").length,
      main.children.length,
      panel?.querySelectorAll(".lvtile").length,
    ].join("|");
    if (shape === liveShape) return;
    liveShape = shape;
    panel?.style.removeProperty("--dcol");
    panel?.style.removeProperty("--dsz");
    main.style.removeProperty("--lvfill");
    if (!stands.matches) return;
    // The room at the parameters' end is not theirs: measured without it.
    const gap0 = pixels(main.style.getPropertyValue("--endgap"));
    const beside = pick.getBoundingClientRect();
    const panelHeight = tall(panel);
    const listHeight = main.scrollHeight - gap0;
    const gap = main.getBoundingClientRect().top - beside.top - panelHeight;
    if (beside.height - gap - panelHeight - listHeight < 1) return;
    const grow = (beside.height - gap) / (panelHeight + listHeight);
    const dial = panel?.querySelector(".dial") ?? null;
    if (panel !== null && dial !== null && panel.classList.contains("cluster")) {
      const now = dial.getBoundingClientRect().width;
      const most = (panel.clientWidth - 32) * 0.34;
      const next = Math.min(most, now + panelHeight * (grow - 1));
      if (next > now + 1) {
        panel.style.setProperty("--dcol", `${next.toFixed(1)}px`);
        panel.style.setProperty("--dsz", `${next.toFixed(1)}px`);
      }
    }
    // The parameters take what is left, down to the foot of «Додати параметри»: whole pixels, rounded down.
    const last = main.lastElementChild;
    const rest = beside.bottom - main.getBoundingClientRect().top - (main.scrollHeight - gap0);
    if (last !== null && rest >= 1) main.style.setProperty("--lvfill", `${Math.floor(last.getBoundingClientRect().height + rest)}px`);
  };

  let figures = false;
  const onResize = () => {
    fitTiles(figures);
    fitLive();
    cut();
    fitRows();
  };

  const quiet = { capture: true, passive: true } as const;
  if (givenBack) window.addEventListener("wheel", onWheelBeside, { passive: true });
  else window.addEventListener("wheel", onWheel, { passive: false });
  window.addEventListener("keydown", onTouch, quiet);
  window.addEventListener("pointerdown", onTouch, quiet);
  window.addEventListener("touchstart", onTouch, quiet);
  window.addEventListener("keydown", onKey);
  window.addEventListener("pointerdown", onDown, quiet);
  window.addEventListener("pointerup", onUp, quiet);
  window.addEventListener("pointercancel", onUp, quiet);
  window.addEventListener("resize", onResize);
  document.addEventListener("scroll", onScroll, quiet);
  document.addEventListener("scrollend", onScrollEnd, quiet);

  return {
    fit(place, keepFigures) {
      figures = keepFigures;
      fitTiles(keepFigures);
      fitLive();
      cut();
      toTheTop(place);
      fitRows();
    },
    stop() {
      halt();
      window.removeEventListener("wheel", onWheel);
      window.removeEventListener("wheel", onWheelBeside);
      window.removeEventListener("keydown", onTouch, quiet);
      window.removeEventListener("pointerdown", onTouch, quiet);
      window.removeEventListener("touchstart", onTouch, quiet);
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("pointerdown", onDown, quiet);
      window.removeEventListener("pointerup", onUp, quiet);
      window.removeEventListener("pointercancel", onUp, quiet);
      window.removeEventListener("resize", onResize);
      document.removeEventListener("scroll", onScroll, quiet);
      document.removeEventListener("scrollend", onScrollEnd, quiet);
    },
  };
}
