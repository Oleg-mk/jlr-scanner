/**
 * Whether the internet is there: what the computer says of itself, and whether our server answered when it was last
 * asked (ADR-0050). Nothing is asked in order to know it.
 */
export type Internet = "on" | "off" | "silent";

let answered = true;
const told = new Set<() => void>();
const tell = (): void => {
  for (const one of told) one();
};
window.addEventListener("online", () => {
  answered = true;
  tell();
});
window.addEventListener("offline", tell);

export const internet = (): Internet => (!navigator.onLine ? "off" : answered ? "on" : "silent");

export function onInternet(one: () => void): () => void {
  told.add(one);
  return () => {
    told.delete(one);
  };
}

/** Our server was asked: whether anything came back. */
export function serverSaid(something: boolean): void {
  answered = something;
  tell();
}
