import type { VehicleContextInput, VinDecodeSnapshot } from "./contracts.generated";
import type { Car } from "./cars";
import table from "./engines.json";
import { show } from "./show/show";
import { decimal, T, unit, W } from "./words";

/** One engine a car had in the years of its marker, from the owner's table. */
export interface Engine {
  id: string;
  picture: string | null;
  /** SDD's word for an engine of that shape on this car ("V8NA"); none where SDD has no word for it. */
  kind: string | null;
  litres: number;
  layout: string;
  fuel: "P" | "D";
  hybrid: string | null;
  breath: "NA" | "T" | "SC" | "TE";
}

type Row = [Engine["id"], Engine["picture"], Engine["kind"], Engine["litres"], Engine["layout"], Engine["fuel"], Engine["hybrid"], Engine["breath"]];
const CARS = table.cars as unknown as Record<string, Row[]>;
const PICTURES = table.pictures as unknown as Record<string, [name: string, width: number, height: number]>;

const FUEL = { P: W("бензин"), D: W("дизель") };
const BREATH = { NA: W("атмосферний"), T: W("турбо"), SC: W("компресор"), TE: W("турбо + ел. компресор") };

export function enginesOf(car: Car): Engine[] {
  const only = show()?.engine;
  const rows = (CARS[car.key] ?? []).filter(([id]) => only === undefined || id === only);
  return rows.map(([id, picture, kind, litres, layout, fuel, hybrid, breath]) => ({
    id,
    picture,
    kind,
    litres,
    layout,
    fuel,
    hybrid,
    breath,
  }));
}

/** "5,0 л · V8 · бензин · атмосферний". */
export const engineWords = (engine: Engine): string =>
  [
    `${decimal(engine.litres.toFixed(1))} ${unit("L")}`,
    engine.layout,
    T(FUEL[engine.fuel]) + (engine.hybrid ? ` ${engine.hybrid}` : ""),
    T(BREATH[engine.breath]),
  ].join(" · ");

/** The engines of the car's years in words; two that read alike have JLR's own names for them beside. */
export function engineRows(car: Car): Array<{ engine: Engine; words: string }> {
  const rows = enginesOf(car).map((engine) => ({ engine, words: engineWords(engine) }));
  return rows.map(({ engine, words }) => ({
    engine,
    words: rows.filter((one) => one.words === words).length > 1 ? `${words} · ${engine.id}` : words,
  }));
}

export function enginePicture(engine: Engine | null): { url: string; name: string; width: number; height: number } | null {
  const picture = engine?.picture ? PICTURES[engine.picture] : undefined;
  if (engine === null || picture === undefined) return null;
  return { url: `${import.meta.env.BASE_URL}engines/${engine.picture}.webp`, name: picture[0], width: picture[1], height: picture[2] };
}

/** What a decoded number says of the engine: its litres, its cylinders and its breath where they are written, its fuel. */
export interface NamedEngine {
  litres: number;
  layout: string | null;
  fuel: Engine["fuel"];
  breath: "NA" | "SC" | null;
}

const DIESEL = /diesel|V6d|V8d|I4d|AJd|AJTD|\bTD|\dDT\b|Tdi|Td5|Puma|DW12|AJ200D/i;
/** JLR's petrol turbo, the GTDi, has the diesel's letters in its name. */
const PETROL = /petrol|GTDi/i;

export function engineInNumber(decoded: VinDecodeSnapshot | null): NamedEngine | null {
  const words = decoded?.attributes.find((attribute) => attribute.name === "Engine")?.value ?? "";
  const litres = [...new Set(words.match(/\d\.\d/g) ?? [])];
  // "5.0L AJ-133 or AJ126 3.0L SC": a row for two engines settles neither.
  if (litres.length !== 1) return null;
  return {
    litres: Number(litres[0]),
    layout: /(?:^|[^A-Z])([VI]\d+)\b/.exec(words)?.[1] ?? null,
    fuel: DIESEL.test(words) && !PETROL.test(words) ? "D" : "P",
    breath: /\bS\/?C\b/i.test(words) ? "SC" : /\bNA\b|Nat Asp/.test(words) ? "NA" : null,
  };
}

/** "5,0 V8", as the car's name has it. */
const engineShort = (engine: Pick<NamedEngine, "litres" | "layout">): string =>
  `${decimal(engine.litres.toFixed(1))}${engine.layout === null ? "" : ` ${engine.layout}`}`;

/** "5,0 V8 бензин": the engine in one breath. */
export const engineBrief = (engine: Engine): string => `${engineShort(engine)} ${T(FUEL[engine.fuel])}${engine.hybrid ? ` ${engine.hybrid}` : ""}`;

/** The model with its engine beside it: the one the person chose, else the one the car's number names (2026-12-27). */
export function modelWithEngine(named: {
  car: Car;
  engine: Engine | null;
  chosen: boolean;
  decoded: VinDecodeSnapshot | null;
}): string {
  const engine = named.chosen && named.engine !== null ? named.engine : engineInNumber(named.decoded);
  return engine === null ? named.car.model : `${named.car.model} ${engineShort(engine)}`;
}

/** "3,0 V6": the engine a car was described with when it was read, by SDD's own words for it; none where the year had several such. */
export function engineOf(car: Car, { powertrain, variant }: Pick<VehicleContextInput, "powertrain" | "variant">): string | null {
  const its = powertrain === null ? [] : enginesOf(car).filter((one) => one.kind === powertrain && (variant === null || variantOf(one.litres, [variant]) !== null));
  const [words, ...others] = new Set(its.map(engineShort));
  return words === undefined || others.length > 0 ? null : words;
}

export const fuelWord = (fuel: Engine["fuel"]): string => T(FUEL[fuel]);

/**
 * The engine a number leaves alone among the year's, or the only one the year
 * had; none while several are left, and none is guessed: the person chooses.
 */
export function engineByNumber(car: Car, decoded: VinDecodeSnapshot | null): Engine | null {
  const list = enginesOf(car);
  const named = engineInNumber(decoded);
  if (named === null) return list.length === 1 ? list[0] : null;
  const kind = decoded?.suggestedPowertrain ?? null;
  const left = list.filter(
    (engine) =>
      engine.litres === named.litres &&
      engine.fuel === named.fuel &&
      (named.layout === null || engine.layout === named.layout) &&
      (named.breath === null || engine.breath === named.breath) &&
      (kind === null || engine.kind === null || engine.kind === kind),
  );
  return left.length === 1 ? left[0] : null;
}

/** SDD's splitting of an engine by its litres ("3L", "2.7L"), where its data splits it. */
export function variantOf(litres: number | null, variants: string[]): string | null {
  if (litres === null) return null;
  return variants.find((variant) => Number.parseFloat(variant) === litres) ?? null;
}
