import { Children, type CSSProperties, type ReactNode } from "react";
import { tileRows } from "../tileRows";

/**
 * A plate's keys on the grid its numbers and tiles stand on (the owner,
 * 2026-12-20): a quarter of the width each, and half in a narrow plate. Keys
 * that need more than one row fill every row of it; before, they huddled at
 * the left with a hole behind them. Fewer keys than a row holds keep their
 * quarter: a key as wide as the window is no key.
 */
export function KeyRow({ children }: { children: ReactNode }) {
  const keys = Children.toArray(children);
  const share = (most: number, index: number) =>
    12 / (keys.length < most ? most : tileRows(keys.length, most)[index]);
  return (
    <div className="key-row">
      <div className="key-row__grid">
        {keys.map((key, index) => (
          <div
            key={index}
            className="key-row__cell"
            style={{ "--of-wide": share(4, index), "--of-narrow": share(2, index) } as CSSProperties}
          >
            {key}
          </div>
        ))}
      </div>
    </div>
  );
}
