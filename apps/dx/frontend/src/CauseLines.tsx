import { T } from "./words";

/** What may be wrong where a block keeps a code (ADR-0054), a line for each. In a short place the first of them stand, and how many more there are. */
export function CauseLines({ causes, most = Number.POSITIVE_INFINITY }: { causes: readonly string[]; most?: number }) {
  if (causes.length === 0) return null;
  // The line that says how many are left takes a place of its own.
  const shown = causes.length > most ? causes.slice(0, most - 1) : causes;
  const left = causes.length - shown.length;
  return (
    <ul className="causelist">
      {shown.map((one) => (
        <li key={one}>{one}</li>
      ))}
      {left > 0 ? <li className="more">{T("Ще {n} — у деталях коду", { n: left })}</li> : null}
    </ul>
  );
}
