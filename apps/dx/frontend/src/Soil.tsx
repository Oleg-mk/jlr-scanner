import type { ReactElement } from "react";
import type { TerrainMode } from "./contracts.generated";

/**
 * What is under the wheels in each of the modes for rough ground (ADR-0068): a scene of 290 by 100 whose ground lies at 60, the
 * middle of it left free for the column that stands there. Side by side their grounds are one line.
 */

const tenth = (value: number): number => Math.round(value * 10) / 10;
type Spot = readonly [x: number, y: number, wide: number, high: number];
const Spots = ({ all }: { all: readonly Spot[] }) => (
  <g className="dots">
    {all.map(([x, y, wide, high]) => (
      <ellipse cx={x} cy={y} rx={wide} ry={high} key={`${x} ${y}`} />
    ))}
  </g>
);

const tuft = (x: number, high: number): string => {
  const blade = (bend: number, aside: number, tall: number) => `M${x} 60q${tenth(high * bend)}${tenth(-high * 0.6)} ${tenth(high * aside)} ${tenth(-high * tall)}`;
  return `${blade(-0.08, -0.5, 0.9)}${blade(-0.06, -0.16, 1.1)}${blade(0.05, 0.22, 1)}${blade(0.1, 0.6, 0.75)}`;
};
const flake = (x: number, y: number, size: number): string =>
  [0, 60, 120]
    .map((turn) => {
      const [dx, dy] = [Math.sin, Math.cos].map((of) => tenth(size * of((turn * Math.PI) / 180)));
      return `M${tenth(x - dx)} ${tenth(y - dy)}L${tenth(x + dx)} ${tenth(y + dy)}`;
    })
    .join("");

const GRASS = [[20, 30], [50, 21], [84, 27], [206, 24], [240, 31], [272, 22]].map(([x, high]) => tuft(x, high)).join("");
const SNOW = [[36, 14, 8], [72, 24, 5.5], [8, 20, 5], [222, 20, 6], [258, 12, 8], [283, 24, 5]].map(([x, y, size]) => flake(x, y, size)).join("");
const GRAVEL: readonly Spot[] = [
  [12, 73, 5, 3.4],
  [33, 84, 7, 4.4],
  [54, 72, 3.6, 2.6],
  [72, 86, 4.6, 3],
  [92, 74, 6, 4],
  [116, 84, 4, 2.8],
  [138, 73, 3.4, 2.4],
  [158, 86, 6, 3.8],
  [180, 74, 4.4, 3],
  [204, 85, 5.4, 3.6],
  [226, 73, 6.4, 4.2],
  [248, 86, 4, 2.6],
  [270, 76, 5, 3.4],
];
const SPLASHES: readonly Spot[] = [
  [30, 44, 3, 4],
  [20, 30, 2.2, 3],
  [91, 46, 2.6, 3.6],
  [101, 33, 2, 2.8],
  [199, 45, 2.8, 3.8],
  [189, 31, 2, 2.8],
  [261, 43, 3, 4],
  [272, 28, 2.2, 3],
];

/** From behind, sunk in its rut. */
const Tyre = ({ x }: { x: number }) => (
  <>
    <rect className="body" x={x - 15} y="26" width="30" height="58" rx="7" />
    <path className="thin" d={`${[34, 43, 52, 61, 70, 79].map((y) => `M${x - 11} ${y}l8-4M${x + 11} ${y}l-8-4`).join("")}M${x} 29v52`} />
  </>
);

const SCENES: Partial<Record<TerrainMode, ReactElement>> = {
  GRASS_GRAVEL_SNOW: (
    <>
      <path d="M0 60H290" />
      <path className="thin" d={GRASS} />
      <path className="thin" d={SNOW} />
      <Spots all={GRAVEL} />
    </>
  ),
  MUD_RUTS: (
    <>
      <path className="pool" d="M33 72H87L82 84H38ZM203 72H257L252 84H208Z" />
      <Tyre x={60} />
      <Tyre x={230} />
      <path d="M0 60H24C34 60 32 84 42 84H78C88 84 86 60 96 60H194C204 60 202 84 212 84H248C258 84 256 60 266 60H290" />
      <path className="thin" d="M104 74q9 6 18 0t18 0 18 0 18 0M4 76q8 5 16 0M270 76q8 5 16 0M92 92q9 5 18 0t18 0 18 0 18 0 18 0" />
      <Spots all={SPLASHES} />
    </>
  ),
  SAND: (
    <>
      <path className="thin" d="M0 50C26 30 52 26 78 38S104 58 118 60M172 60C196 54 214 26 246 26S278 40 290 50" />
      <path className="body" d="M0 60C24 46 60 44 96 60ZM194 60C226 44 264 44 290 60Z" />
      <path d="M0 60C24 46 60 44 96 60H194C226 44 264 44 290 60" />
      <path className="thick" d="M48 48V8M48 32H38q-4 0-4-4V19M48 26h9q4 0 4-4V13" />
      <circle className="thin" cx="246" cy="12" r="8" />
      <path
        className="thin"
        d="M10 74q12-6 24 0t24 0 24 0M104 72q12-6 24 0t24 0 24 0 24 0M214 74q12-6 24 0t24 0 24 0M30 88q12-6 24 0t24 0 24 0 24 0 24 0M172 88q12-6 24 0t24 0 24 0 24 0"
      />
    </>
  ),
  ROCK_CRAWL: (
    <>
      <path className="body" d="M3 60 12 36 34 18 62 23 82 42 90 60ZM200 60 209 43 228 31 254 15 277 30 287 60Z" />
      <path d="M0 60H3L12 36 34 18 62 23 82 42 90 60H200L209 43 228 31 254 15 277 30 287 60H290" />
      <path className="thin" d="M34 18 42 42 82 42M42 42 28 60M62 23 42 42M12 36 42 42M254 15 246 41 209 43M246 41 262 60M277 30 246 41" />
      <path className="body" d="M82 60 87 51 95 52 99 60Z" />
      <path d="M82 60 87 51 95 52 99 60" />
      <path className="thin" d="M8 74 36 82 66 73 98 84 132 74 168 83 204 73 240 82 284 74M36 82 42 97M98 84 92 97M168 83 176 97M240 82 232 97M132 74 126 88" />
    </>
  ),
};

/** What it shows is said under it in words. */
export const Soil = ({ mode }: { mode: TerrainMode }) => (
  <svg className="trsoil" viewBox="0 0 290 100" aria-hidden="true">
    {SCENES[mode]}
  </svg>
);
