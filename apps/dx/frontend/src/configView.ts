import configWords from "./configwords.json";
import type { CcfReadSnapshot, ModulePassportSnapshot, PassportReading } from "./contracts.generated";
import reasonWords from "./reasons.json";
import type { Block } from "./view";
import { language, said, type Wording } from "./words";

/**
 * «Конфігурація і програми блоків» (the owner, 2026-12-08: «так роби»): the
 * car's configuration as SDD shows it to a person, and each answered block's
 * software set against JLR's own catalogue (ADR-0033: a comparison, never a
 * verdict). Writing either is in plans.
 */

const OURS = configWords as Record<string, string>;
const REASONS = reasonWords as unknown as Record<string, Wording>;

/** A value SDD gives no words: ours where the configuration's causes have them («PARAM=OPTION»), else none. */
function unnamed(parameter: string, option: string | null): string | null {
  const ours = option === null ? undefined : REASONS[`${parameter}=${option}`];
  if (ours === undefined) return null;
  const words = said(ours);
  const at = words.indexOf(": ");
  return at < 0 ? words : words.slice(at + 2);
}

/** A text of the configuration in the language chosen: ours in Ukrainian (reviewed by the owner on 2026-12-08), SDD's own English and Russian. */
export function configText(en: string | null | undefined, ru: string | null | undefined): string {
  const english = (en ?? "").trim();
  const russian = (ru ?? "").trim();
  if (language() === "en") return english || russian;
  if (language() === "ru") return russian || english;
  return OURS[english] ?? english;
}

export interface ConfigRow {
  key: string;
  title: string;
  value: string;
  /** The value is the parameter's own name: the thing is fitted. */
  fitted: boolean;
  options: Array<{ text: string; current: boolean }>;
}

export interface ConfigGroup {
  key: string;
  title: string;
  /** A group of one parameter of its own name has no heading of its own. */
  solo: boolean;
  rows: ConfigRow[];
}

/** An option that is no choice of a person's: undefined, reserved, an error. */
const NOT_A_CHOICE = /^(UNDEF\w*|ERR\w*|RESERVED\w*|INVALID\w*|NOT_USED\w*|UNUSED\w*|NOT_DEF\w*|NA_RESERVED\w*)$/i;

/**
 * The parameters SDD's editor shows a person, by group, in the configuration's
 * order, as the prototype has them: one that is a choice among options, never a
 * text and never the VIN or what is read from it; named by its own title, or
 * its group's where it has none.
 */
export function configOf(configuration: CcfReadSnapshot | null): ConfigGroup[] {
  const groups: ConfigGroup[] = [];
  const seen = new Set<string>();
  for (const one of configuration?.readings ?? []) {
    const choices = (one.options ?? []).filter((option) => option.name !== "" && !NOT_A_CHOICE.test(option.name));
    // A parameter whose group SDD gives no name is not shown, as in the prototype.
    if (!one.display || one.kind === "ASCII" || choices.length === 0 || one.groupTitleEn.trim() === "") continue;
    if (/VIN|IDENTIFICATION/i.test(`${one.parameter} ${one.group} ${one.titleEn} ${one.groupTitleEn}`)) continue;
    const key = `${one.block}|${one.parameter}`;
    if (seen.has(key)) continue;
    seen.add(key);
    const named = one.titleEn.trim() !== "" && one.titleEn !== one.groupTitleEn;
    const title = (named ? configText(one.titleEn, one.titleRu) : configText(one.groupTitleEn, one.groupTitleRu)) || one.parameter;
    const current = (one.options ?? []).find((option) => option.name === one.optionName);
    const wordless = current !== undefined && current.textEn.trim() === "";
    const value = (wordless ? unnamed(one.parameter, one.optionName) : null) ?? (configText(one.valueEn, one.valueRu) || one.hex || "—");
    const row: ConfigRow = {
      key,
      title,
      value,
      fitted: (one.valueEn ?? "") !== "" && one.valueEn === (named ? one.titleEn : one.groupTitleEn),
      // As the prototype lists them: the options SDD names in words, and the one the car holds.
      options: choices
        .filter((option) => option.textEn.trim() !== "" || option.name === one.optionName)
        .map((option) => ({
          text: option.textEn.trim() !== "" ? configText(option.textEn, option.textRu) : (unnamed(one.parameter, option.name) ?? option.name),
          current: option.name === one.optionName,
        })),
    };
    const group = groups.find((known) => known.key === one.group);
    if (group) group.rows.push(row);
    else groups.push({ key: one.group, title: configText(one.groupTitleEn, one.groupTitleRu) || one.group, solo: false, rows: [row] });
  }
  for (const group of groups) group.solo = group.rows.length === 1 && group.rows[0].title === group.title;
  return groups;
}

export interface SoftwareRow {
  block: string;
  /** The assembly the block reports, as it reports it. */
  assembly: string;
  software: string | null;
  /** Every number the catalogue names for it agrees. */
  agrees: boolean;
  /** How many assemblies of the block the catalogue carries, and which came after the one carried. */
  known: number;
  later: string[];
}

const ASSEMBLY_IDENTIFIERS = ["0xF113", "0xF112", "0xF111"];
const SOFTWARE_IDENTIFIER = "0xF188";
const COMPARED = new Set(["AGREES", "DIFFERS", "NO_ASSEMBLY"]);
/** «AW93-14C184-AB» without its last part: the base its later issues share. */
const baseOf = (number: string): string => number.slice(0, Math.max(0, number.lastIndexOf("-")));

/** Each block that answered, where JLR's catalogue carries it: its assembly and software against the catalogue's. */
export function softwareOf(passports: ModulePassportSnapshot | null, blocks: Block[]): SoftwareRow[] {
  const assemblies = passports?.assemblies ?? {};
  const rows: SoftwareRow[] = [];
  for (const block of blocks) {
    const known = assemblies[block.id] ?? [];
    const readings = (passports?.readings ?? []).filter((one): one is PassportReading & { value: string } => one.ecuFamily === block.id && one.value !== null && one.value.trim() !== "");
    if (known.length === 0 || readings.length === 0) continue;
    const carrier = readings.find((one) => one.catalogue?.partType === "Assembly");
    const assembly = carrier ?? readings.find((one) => ASSEMBLY_IDENTIFIERS.includes(one.identifier.toUpperCase().replace("0X", "0x")));
    const software =
      readings.find((one) => one.catalogue?.partType === "Strategy") ?? readings.find((one) => one.identifier.toUpperCase() === SOFTWARE_IDENTIFIER.toUpperCase());
    const compared = readings.filter((one) => one.catalogue !== null && one.catalogue !== undefined && COMPARED.has(one.catalogue.state));
    const carried = carrier?.catalogue?.assembly ?? assembly?.value ?? "";
    rows.push({
      block: block.id,
      assembly: assembly?.value.trim() ?? "—",
      software: software?.value.trim() ?? null,
      agrees: compared.length > 0 && compared.every((one) => one.catalogue?.state === "AGREES"),
      known: known.length,
      later: carried === "" ? [] : [...new Set(known.filter((one) => baseOf(one) === baseOf(carried) && one > carried))].sort().slice(0, 3),
    });
  }
  return rows;
}
