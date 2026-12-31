import { vehicleImageUrl } from "../../../look/vehicleBody";
import type { VehicleCatalogueSnapshot } from "./contracts.generated";
import engineTable from "./engines.json";
import { T } from "./words";

/** A car of the list: SDD's programme and the years one of its markers stands for. */
export interface Car {
  /** "L319 MY10": the name the tables of this application know it by. */
  key: string;
  programme: string;
  marker: string;
  make: "Jaguar" | "Land Rover";
  model: string;
  from: number;
  /** The last model year; none where the marker stands for every year after. */
  to: number | null;
}

/** What people call the cars SDD names by programme. Never extended by a guess: a programme that is not here is not listed. */
const NAMES: Record<string, readonly [make: Car["make"], model: string]> = {
  X100: ["Jaguar", "XK8"],
  X150: ["Jaguar", "XK"],
  X152: ["Jaguar", "F-Type"],
  X202: ["Jaguar", "S-Type"],
  X250: ["Jaguar", "XF"],
  X260: ["Jaguar", "XF"],
  X350: ["Jaguar", "XJ"],
  X351: ["Jaguar", "XJ"],
  X400: ["Jaguar", "X-Type"],
  X760: ["Jaguar", "XE"],
  X761: ["Jaguar", "F-Pace"],
  L316: ["Land Rover", "Defender"],
  L319: ["Land Rover", "Discovery 4"],
  L320: ["Land Rover", "Range Rover Sport"],
  L322: ["Land Rover", "Range Rover"],
  L359: ["Land Rover", "Freelander 2"],
  L405: ["Land Rover", "Range Rover"],
  L494: ["Land Rover", "Range Rover Sport"],
  L538: ["Land Rover", "Range Rover Evoque"],
  L538C: ["Land Rover", "Range Rover Evoque Convertible"],
  L538JV: ["Land Rover", "Range Rover Evoque"],
  L550: ["Land Rover", "Discovery Sport"],
};

/** The cars the loaded data can describe, by make, model and year. */
export function carsOf(catalogue: VehicleCatalogueSnapshot): Car[] {
  const known = engineTable.cars as Record<string, unknown>;
  return catalogue.programmes
    .flatMap(({ program, markers }) => {
      const name = NAMES[program];
      if (name === undefined) return [];
      return markers.flatMap(({ marker, modelYearFrom, modelYearTo }): Car[] => {
        const key = `${program} ${marker}`;
        if (modelYearFrom === null || !(key in known)) return [];
        // One programme carried two names: the Discovery 3 became the 4 in 2010.
        const model = program === "L319" && modelYearFrom < 2010 ? "Discovery 3" : name[1];
        return [{ key, programme: program, marker, make: name[0], model, from: modelYearFrom, to: modelYearTo }];
      });
    })
    .sort(
      (a, b) =>
        a.make.localeCompare(b.make, "en") ||
        a.model.localeCompare(b.model, "en") ||
        a.from - b.from ||
        a.programme.localeCompare(b.programme, "en"),
    );
}

/** "2010–2011", "2010", "2017 і новіші". */
export function yearsOf(car: Car): string {
  if (car.to === null) return T("{y} і новіші", { y: car.from });
  return car.to === car.from ? String(car.from) : `${car.from}–${car.to}`;
}

/** A car of two seats: whoever draws its cabin draws none behind them. Of the cars in the list it is the F-Type alone. */
export const isTwoSeater = ({ programme }: Pick<Car, "programme">): boolean => programme === "X152";

/** The car as people call it: a Range Rover without its maker's name before it. */
export const carName = ({ make, model }: Car): string => (model.startsWith("Range Rover") ? model : `${make} ${model}`);

/** Every word typed must be found in the make, the model, the years or the code; a year is found inside a span. */
export function carFits(car: Car, asked: string): boolean {
  const text = `${car.make} ${car.model} ${yearsOf(car)} ${car.programme} ${car.marker}`.toLowerCase();
  return asked
    .toLowerCase()
    .split(/\s+/)
    .filter(Boolean)
    .every((word) =>
      /^(19|20)\d\d$/.test(word) ? Number(word) >= car.from && Number(word) <= (car.to ?? Infinity) : text.includes(word),
    );
}

// One copy of the owner's pictures serves both applications; ProwlOne's window keeps it.
const PICTURES = import.meta.glob<string>("../../../scanner/frontend/public/vehicles/*.webp", {
  query: "?url",
  import: "default",
  eager: true,
});
const PICTURE = new Map(Object.entries(PICTURES).map(([path, url]) => [path.split("/").pop(), url]));

/** The car's picture, or none where the owner has not drawn one. */
export function pictureOf(car: Car, year: number): string | null {
  return PICTURE.get(vehicleImageUrl(car.programme, year, null)?.split("/").pop() ?? "") ?? null;
}
