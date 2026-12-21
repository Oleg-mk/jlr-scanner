import type { ModuleSurveyEntry } from "./contracts.generated";

/**
 * The values of the car's own battery monitor that the battery's page names
 * (the owner, 2026-12-15), by identifier: the 12 V battery, then the hybrids'
 * traction battery. `402B` is the current of the earlier cars, shown in the
 * row of `4090`. The core reads every value a block keeps of the battery; the
 * page shows these.
 */
export const BATTERY_IDENTIFIERS: readonly string[] = [
  "4028", "402A", "4090", "402B", "4029", "0304", "4025", "401D", "41F6", "4058", "4027", "4020", "41EA", "41DA",
  "401E", "4021", "4026", "401C", "4047", "402E",
  "4800", "4801", "480D", "4815", "4816", "4818", "483F", "4840", "4841",
];

/** "0x4028" as the core writes an identifier, and as the page names it: "4028". */
export const plainIdentifier = (identifier: string): string => identifier.replace(/^0x/i, "").toUpperCase();

const NAMED = new Set(BATTERY_IDENTIFIERS);

/** Whether the data say that the block keeps one of them: known without asking the car anything. */
export const keepsBattery = (entry: ModuleSurveyEntry): boolean =>
  entry.readableIdentifiers.some((one) => NAMED.has(plainIdentifier(one.identifier)));

/** The block that gives the battery's values where two keep them: on the first car read, the gateway gave every one and the body block refused them. */
export const FIRST_KEEPER = "GWM";
