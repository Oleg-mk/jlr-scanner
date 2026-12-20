/** A whole number with thin spaces, the way a mileage is read. */
export function grouped(value: number): string {
  return Math.round(value).toLocaleString("uk-UA").replace(/\u00a0/g, "\u202f");
}
