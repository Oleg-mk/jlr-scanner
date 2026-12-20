/**
 * How the tiles under the instruments share the width (the owner, 2026-12-20),
 * and the keys of a plate, and the steps of the session in a narrow window:
 * every row of them fills it, two take a half each and four a quarter. More
 * than fit in one row go into rows as even as they can be, the longer ones
 * first, so that no hole is left at the end of the last.
 *
 * For each tile, the number of tiles in the row it stands in.
 */
export function tileRows(count: number, most: number): number[] {
  const rows = Math.ceil(count / most);
  const sizes: number[] = [];
  for (let row = 0; row < rows; row += 1) {
    const inRow = Math.ceil((count - sizes.length) / (rows - row));
    sizes.push(...Array<number>(inRow).fill(inRow));
  }
  return sizes;
}
