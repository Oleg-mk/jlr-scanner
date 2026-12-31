import { invoke } from "@tauri-apps/api/core";
import { hasTauriRuntime } from "./files";
import { helpLanguageFor } from "./helpLanguage";
import { currentLanguage, productLanguage, t, type Language } from "./i18n";

/**
 * The parameter names in the interface's language (ADR-0025).
 *
 * Every reading arrives named in SDD's English. The table of our own wording
 * is compiled into the application, not carried by the loaded library, and is
 * fetched once per language and kept. A name the table does not carry is
 * shown in its English — one name at a time, never guessed at, never filled
 * from the other language.
 *
 * The English is the identity: it is what the library holds, what a tester
 * quotes, and what every report keeps whatever the interface says.
 */
export interface ParameterNameClient {
  load(language: "ukr" | "rus"): Promise<Record<string, string>>;
}

class TauriParameterNameClient implements ParameterNameClient {
  load(language: "ukr" | "rus") {
    return invoke<Record<string, string>>("get_parameter_names", { language });
  }
}

/** In a browser there is no table, so every name stays English. */
class BrowserParameterNameClient implements ParameterNameClient {
  load() {
    return Promise.resolve({});
  }
}

export const defaultParameterNameClient: ParameterNameClient = hasTauriRuntime()
  ? new TauriParameterNameClient()
  : new BrowserParameterNameClient();

let loaded: Language | null = null;
let names: Record<string, string> = {};
/** Which request is the current one: a slower earlier answer must not win. */
let pending = 0;

/**
 * Fetch the table for `language`, once. English needs none. Resolves to true
 * when the names on screen should be redrawn.
 */
export async function loadParameterNames(
  language: Language,
  client: ParameterNameClient = defaultParameterNameClient,
): Promise<boolean> {
  if (loaded === language) return false;
  const token = (pending += 1);
  const code = productLanguage(language);
  let table: Record<string, string> = {};
  if (code !== null) {
    try {
      table = await client.load(code);
    } catch {
      // A table that will not load leaves the names in English, which is
      // what a missing row does too. Nothing is invented to cover it.
      table = {};
    }
  }
  // Languages can be switched faster than a table arrives. An answer that is
  // no longer the one asked for is dropped rather than shown.
  if (token !== pending) return false;
  loaded = language;
  names = table;
  return true;
}

/**
 * SDD's names that say another thing than JLR's own description of the value
 * does, and our words for the value (ADR-0030, amended 2026-12-15). `0x402E`
 * is titled a loss of charge and described as `Battery Charge Input - Pre
 * PDI`: the charge the battery took before the car was prepared for sale.
 * Read by its title, it tells the owner of a sound battery that it is worn.
 *
 * Not rows of the table above: that one says how an English phrase reads in
 * another language and claims nothing about a car (ADR-0025). These are keyed
 * by SDD's whole name, so a name SDD changes is shown as SDD changed it.
 */
const SAID_OTHERWISE: Record<string, string> = {
  "Vehicle Battery - Amp Hour Charge Loss":
    "Battery charge input before the pre-delivery inspection (PDI)",
};

/**
 * Our words for a value SDD's own name misstates, in the interface's
 * language, or null where the name stands. The caller with room for both puts
 * SDD's name beside them: it is what the report keeps and what SDD shows.
 */
export function saidOtherwise(english: string): string | null {
  const ours = SAID_OTHERWISE[english];
  return ours === undefined ? null : t(ours);
}

/**
 * Our words for a value SDD's name misstates; otherwise our word for the name
 * where we have one; otherwise SDD's own name in the language chosen for
 * SDD's text, when the loaded data carries it (ADR-0034, amended 2026-10-03);
 * otherwise SDD's English. The same order the fault-code wording follows.
 */
export function parameterName(english: string, sddTexts?: Record<string, string>): string {
  const otherwise = saidOtherwise(english);
  if (otherwise !== null) return otherwise;
  const ours = loaded === currentLanguage() ? names[english] : undefined;
  return ours ?? carried(sddTexts) ?? english;
}

/** What the data say in the interface's language: our Ukrainian, which SDD has none of (ADR-0061), or SDD's own other language. */
function carried(texts: Record<string, string> | undefined): string | undefined {
  const ours = currentLanguage() === "uk" ? texts?.ukr : undefined;
  const choice = helpLanguageFor(currentLanguage());
  return ours || (choice === "eng" ? undefined : texts?.[choice]) || undefined;
}

/**
 * A decoded state's name under the same choice: SDD's other language where
 * that pack names the state, otherwise as decoded.
 */
export function stateName(state: string | null, sddTexts?: Record<string, string>): string | null {
  return state === null ? null : (carried(sddTexts) ?? state);
}

/** The texts of one parameter of a readable identifier, by language, from the survey's per-language lists. */
export function parameterTexts(
  summary: { parameterTexts?: Record<string, string[]> },
  index: number,
): Record<string, string> {
  const texts: Record<string, string> = {};
  for (const [language, list] of Object.entries(summary.parameterTexts ?? {})) {
    const name = list[index];
    if (name !== undefined) texts[language] = name;
  }
  return texts;
}

/** For tests: forget what was loaded. */
export function resetParameterNames() {
  loaded = null;
  names = {};
  pending = 0;
}
