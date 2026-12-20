/**
 * The colours of the live chart's lines, shared with the table that is its
 * legend. Ten a person tells apart on the dark plate; the eleventh repeats.
 * Chosen by measurement (2026-12-20): each stands 4.4 to 1 or more against the
 * ground, and no two come closer than 8.6 (OKLab, times a hundred) for any eye,
 * one that mixes red and green or blue and yellow included. The first few, which
 * are what is usually drawn, stand the furthest apart.
 */
export const CHART_COLOURS = [
  "#1881e1",
  "#e9e64a",
  "#be651a",
  "#59fce1",
  "#907691",
  "#c7a01e",
  "#48b8bb",
  "#a195f7",
  "#f7aafe",
  "#ef7d83",
];

export function chartColour(index: number): string {
  return CHART_COLOURS[index % CHART_COLOURS.length];
}
