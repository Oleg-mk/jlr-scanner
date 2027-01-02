import type { MileageReading, MileageSurveySnapshot } from "./contracts.generated";
import type { Block, View } from "./view";

/**
 * «Пробіг по блоках» (the owner, 2026-12-08; ADR-0024 and its amendments): every
 * block that keeps a running total and was asked, its number or why there is
 * none, and the difference from the highest number as the core worked it out.
 * Nothing here is a verdict, in words or in colour. A block the configuration
 * rules out is not listed; the blocks not read yet and those of a silent line
 * are counted under the table.
 */

/** The cluster: the block whose number the driver sees. */
export const CLUSTER = "IPC";

/**
 * What a block's number is: compared as it stands, shown as the other blocks
 * read the same count, read with its bytes the other way round, the lower part
 * of the count, not to be compared, no such number, or no answer.
 */
export type MileageKind = "num" | "scale" | "turned" | "part" | "apart" | "declined" | "silent";

export interface MileageRow {
  block: Block;
  kind: MileageKind;
  /** The number shown, in the unit of the car's count. */
  km: number | null;
  unit: string;
  /** What the data would have made of it for this block, where they scale it otherwise. */
  own: number | null;
  /** Whether it is compared with the highest number. */
  compare: boolean;
  /** From the highest number. */
  diff: number | null;
  /** Of the other units, or of the two ways round: why it is not compared. */
  twoWays: boolean;
}

export interface MileageTable {
  rows: MileageRow[];
  compared: MileageRow[];
  /** The rows that carry a number. */
  numbers: MileageRow[];
  max: number | null;
  unit: string;
  /** The compared rows equal to the highest number. */
  agree: number;
  /** Blocks whose data name a mileage and that are not read yet: no kilometres come through a gateway either. */
  notRead: number;
  /** Blocks on a silent line that may keep one. */
  quiet: number;
}

const OUT_OF_THE_LIST: ReadonlySet<Block["state"]> = new Set(["out", "unseen", "pending", "now"]);
const SILENT_ROW: ReadonlySet<Block["state"]> = new Set(["must", "in", "unk", "fail", "ok", "codes", "okout", "mute"]);

/** The core's own words on a reading, by how they begin: they are its, not ours. */
const said = (reading: MileageReading, opening: string): boolean => (reading.note ?? "").startsWith(opening);

export function kindOf(reading: MileageReading): MileageKind {
  if (reading.negativeResponse !== null || said(reading, "no mileage is stored")) return "declined";
  if (reading.number === null) return reading.state === "SUCCEEDED" ? "apart" : "silent";
  if (said(reading, "the same count as")) return "scale";
  if (said(reading, "its three bytes stand the other way round")) return "turned";
  if (said(reading, "equal to the lower part")) return "part";
  return reading.difference === null ? "apart" : "num";
}

/** What the data's scale would have made of a number shown as the others read it: "4041.3 km" in the core's note. */
function ownOf(reading: MileageReading): number | null {
  const found = /scales it to ([\d.]+)/.exec(reading.note ?? "");
  return found === null ? null : Number(found[1]);
}

/** Of a block's readings the one its row shows: a compared number with nothing said of it, then any compared, any number, a refusal, silence. */
function best(readings: MileageReading[]): MileageReading {
  const rank = (one: MileageReading) =>
    one.difference !== null && one.number !== null && one.note === null
      ? 0
      : one.difference !== null && one.number !== null
        ? 1
        : one.number !== null
          ? 2
          : one.negativeResponse !== null
            ? 3
            : 4;
  return [...readings].sort((a, b) => rank(a) - rank(b))[0];
}

export function mileageOf(blocks: Block[], survey: MileageSurveySnapshot | null): MileageTable {
  const current = (survey?.readings ?? []).filter((one) => one.kind === "CURRENT");
  const refused = new Set((survey?.refused ?? []).map((one) => one.ecuFamily));
  const rows: MileageRow[] = [];
  let notRead = 0;
  let quiet = 0;
  for (const block of blocks) {
    const own = current.filter((one) => one.ecuFamily === block.id);
    if ((own.length === 0 && !refused.has(block.id)) || OUT_OF_THE_LIST.has(block.state)) continue;
    if (block.state === "notread" || block.state === "gate" || block.gateway !== null || own.length === 0) {
      notRead += 1;
      continue;
    }
    if (block.state === "bus") {
      if (block.presence !== "out") quiet += 1;
      continue;
    }
    const reading = best(own);
    const kind = kindOf(reading);
    if (kind === "silent" && !SILENT_ROW.has(block.state)) continue;
    const compare = kind === "num" || kind === "scale" || kind === "turned";
    rows.push({
      block,
      kind,
      km: reading.number,
      unit: reading.unit ?? survey?.unit ?? "km",
      own: kind === "scale" ? ownOf(reading) : null,
      compare,
      diff: compare ? reading.difference : null,
      twoWays: kind === "apart" && reading.number === null,
    });
  }
  const compared = rows.filter((row) => row.compare);
  const max = survey?.highest ?? (compared.length ? Math.max(...compared.map((row) => row.km ?? 0)) : null);
  const rank = (row: MileageRow) =>
    row.block.id === CLUSTER ? 0 : row.compare ? 1 : row.kind === "part" || row.kind === "apart" ? 2 : row.kind === "declined" ? 3 : 4;
  rows.sort(
    (a, b) =>
      rank(a) - rank(b) ||
      (a.compare && b.compare ? Math.abs(b.diff ?? 0) - Math.abs(a.diff ?? 0) : 0) ||
      a.block.id.localeCompare(b.block.id),
  );
  return {
    rows,
    compared,
    numbers: rows.filter((row) => row.km !== null),
    max: compared.length ? max : null,
    unit: survey?.unit ?? compared[0]?.unit ?? "km",
    agree: compared.filter((row) => Math.abs(row.diff ?? 1) < 1e-9).length,
    notRead,
    quiet,
  };
}

/** How far the car has gone: what its panel shows, or where that has told nothing, what the most of its blocks count. */
export interface Gone {
  value: number;
  unit: string;
  isPanel: boolean;
}
export function goneOf(view: View, survey: MileageSurveySnapshot | null): Gone | null {
  const panel = mileageOf(view.blocks, survey).compared.find(({ block }) => block.id === CLUSTER);
  if (panel?.km != null) return { value: panel.km, unit: panel.unit, isPanel: true };
  return view.mileage === null ? null : { value: view.mileage.value, unit: view.mileage.unit, isPanel: false };
}
