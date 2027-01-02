import { T, W, whole } from "../words";
import { show, type Show } from "./show";

const WORDS: Record<keyof Show["whole"], string> = {
  models: W("У показі — одна модель. У програмі їх {n}."),
  complaints: W("У показі — частина скарг. У програмі для цього авто їх {n}."),
  parameters: W("У показі — частина значень. У програмі для цього авто їх {n}."),
};

/** Where the show has a part of a list: how long it is in the program. Nothing in the program itself. */
export function InProgram({ of }: { of: keyof Show["whole"] }) {
  const shown = show();
  return shown === null ? null : <p className="inprogram">{T(WORDS[of], { n: whole(shown.whole[of]).replaceAll(" ", "\u00a0") })}</p>;
}
