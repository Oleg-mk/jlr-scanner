import configWords from "./configwords.json";
import type { CcfOptionText, CcfReadSnapshot, ModulePassportSnapshot, PassportReading } from "./contracts.generated";
import reasonWords from "./reasons.json";
import type { Block } from "./view";
import { counts, decimal, language, raised, said, T, unit, whole, type Wording } from "./words";

/**
 * «Конфігурація і програми блоків» (the owner, 2026-12-08: «так роби»): the
 * car's configuration as SDD shows it to a person, and each answered block's
 * software set against JLR's own catalogue (ADR-0033: a comparison, never a
 * verdict). Writing either is in plans.
 */

const OURS = configWords as Record<string, string>;
const REASONS = reasonWords as unknown as Record<string, Wording>;

/**
 * A name that is a number: «MY201400» is the year 2014 and «MY201450» its second half, «NUM_03» is three, «26K» so
 * many kilometres, «DELAY_30S» seconds, «150A» amperes, «3_58» a ratio, «235_60_R18» a tyre.
 */
const NUMBERED: ReadonlyArray<readonly [RegExp, (...parts: Array<string | undefined>) => string]> = [
  [/^MY(20\d\d)(50)?(?:\d\d)?$/, (year, half) => (half ? decimal(`${year}.5`) : `${year}`)],
  [/^NUM_0*(\d+)$/, (count) => `${count}`],
  [/^(\d+)K$/, (thousands) => `${whole(Number(thousands) * 1000)} ${unit("km")}`],
  [/^(?:DELAY_0*(\d+)S|0*(\d+)_SECS|HOMESAFE_LIGHTING_0*(\d+))$/, (...seconds) => `${seconds.find(Boolean)} ${unit("s")}`],
  [/^(\d+)A$/, (amperes) => `${amperes} ${unit("A")}`],
  [/^(\d)_(\d{2,3})$/, (entire, part) => decimal(`${entire}.${part}`)],
  [/^(\d{3})_(\d\d)_(R\d\d)(?:_(.+))?$/, (width, height, rim, rest) => [`${width}/${height}`, rim, ...(rest ?? "").split("_")].filter(Boolean).join(" ")],
];
function numbered(option: string): string | null {
  for (const [name, says] of NUMBERED) {
    const found = name.exec(option);
    if (found !== null) return says(...found.slice(1));
  }
  return null;
}

/**
 * How far and how long a car goes from one service to the next. SDD keeps the two bytes of each number as two parameters
 * with one list of options, and on some cars calls them a distance recorded and fuel.
 */
const DISTANCE: Wording = ["Пробіг між обслуговуваннями", "Distance between services", "Пробег между обслуживаниями"];
const TIME: Wording = ["Час між обслуговуваннями", "Time between services", "Время между обслуживаниями"];
const IN_TWO_BYTES: ReadonlyArray<readonly [first: string, second: string, title: Wording]> = [
  ["PARAM_CCF_SERV_INT_KM_MSB", "PARAM_CCF_SERV_INT_KM_LSB", DISTANCE],
  ["PARAM_CCF_IPK_SERV_INTERVAL_MSB", "PARAM_CCF_IPK_SERV_INTERVAL_LSB", DISTANCE],
  ["PARAM_CCF_IPK_REC_SERV_FUEL_1", "PARAM_CCF_IPK_REC_SERV_FUEL_2", TIME],
];
const isInDays = (parameter: string): boolean => IN_TWO_BYTES.some(([first, second, title]) => title === TIME && (parameter === first || parameter === second));

/**
 * Settings SDD gives no name of their own, under a group's name that says something else: a cooling fan under "Trailer/towing",
 * the side of the wheel under "Drive type". Every other setting without a name is what its group is called.
 */
const WITHOUT_A_NAME: Readonly<Record<string, Wording>> = {
  PARAM_CCF_HAND_OF_DRIVE: ["Розташування керма", "Steering wheel side", "Расположение руля"],
  PARAM_CCF_TOWING_ENG_COOLING_FAN: ["Вентилятор охолодження двигуна", "Engine cooling fan", "Вентилятор охлаждения двигателя"],
  PARAM_CCF_BUMPER_TYPE: ["Тип бампера", "Bumper type", "Тип бампера"],
  PARAM_CCF_VEH_HORN_ON_ALARM: ["Звуковий сигнал авто під час тривоги", "Vehicle horn on alarm", "Звуковой сигнал автомобиля при тревоге"],
  PARAM_CCF_EXT_LIGHT_DEDICATED_DRL_BEHAVIOUR: ["Робота денних ходових вогнів", "Daytime running lamp behaviour", "Работа дневных ходовых огней"],
  PARAM_CCF_EXT_LIGHT_WAKEUP_SEQUENCE: ["Послідовність увімкнення зовнішнього світла", "Exterior light wake-up sequence", "Последовательность включения наружного света"],
  PARAM_CCF_EXT_LIGHT_SHUTDOWN_SEQUENCE: ["Послідовність вимкнення зовнішнього світла", "Exterior light shutdown sequence", "Последовательность выключения наружного света"],
  PARAM_CCF_INT_LIGHT_WAKEUP_SEQUENCE: ["Послідовність увімкнення світла в салоні", "Interior light wake-up sequence", "Последовательность включения света в салоне"],
};

/** A value SDD gives no words: ours where there are («PARAM=OPTION», with the configuration's causes), the number where it is one, else none. */
function unnamed(parameter: string, option: string): string | null {
  const ours = REASONS[`${parameter}=${option}`];
  if (ours === undefined) {
    if (/^UNDEF/i.test(option)) return configText("Undefined", "Не определено");
    return isInDays(parameter) && /^\d+$/.test(option) ? `${option} ${counts(Number(option), "день", "дні", "днів")}` : numbered(option);
  }
  const words = said(ours);
  const at = words.indexOf(": ");
  return raised(at < 0 ? words : words.slice(at + 2));
}

/** A text of the configuration in the language chosen: ours in Ukrainian (reviewed by the owner on 2026-12-08), SDD's own English and Russian. */
export function configText(en: string | null | undefined, ru: string | null | undefined): string {
  const english = (en ?? "").trim();
  // One text of SDD's own has its translator's note left in it.
  const russian = (ru ?? "").replace("Reviewer preferential term change", "").trim();
  if (language() === "en") return english || russian;
  if (language() === "ru") return russian || english;
  return OURS[english] ?? english;
}

export interface ConfigRow {
  key: string;
  title: string;
  value: string;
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
  const byUs = new Set<string>();
  const held = new Map((configuration?.readings ?? []).map((one) => [one.parameter, one.optionName]));
  const asOne = IN_TWO_BYTES.filter(([first, second]) => held.get(first) != null && held.get(first) === held.get(second));
  for (const one of configuration?.readings ?? []) {
    const choices = (one.options ?? []).filter((option) => option.name !== "" && !NOT_A_CHOICE.test(option.name));
    // A parameter whose group SDD gives no name is not shown, as in the prototype.
    if (!one.display || one.kind === "ASCII" || choices.length === 0 || one.groupTitleEn.trim() === "") continue;
    if (/VIN|IDENTIFICATION/i.test(`${one.parameter} ${one.group} ${one.titleEn} ${one.groupTitleEn}`)) continue;
    const key = `${one.block}|${one.parameter}`;
    if (seen.has(key)) continue;
    seen.add(key);
    if (asOne.some(([, second]) => second === one.parameter)) continue;
    const named = one.titleEn.trim() !== "" && one.titleEn !== one.groupTitleEn;
    const ours = asOne.find(([first]) => first === one.parameter)?.[2] ?? (named ? undefined : WITHOUT_A_NAME[one.parameter]);
    if (ours !== undefined) byUs.add(key);
    const title = ours !== undefined ? said(ours) : (named ? configText(one.titleEn, one.titleRu) : configText(one.groupTitleEn, one.groupTitleRu)) || one.parameter;
    // SDD calls two options of a list by one name here and there, and has words for one of them only.
    const wordless = one.optionName !== null && one.valueEn === one.optionName;
    const isHeld = (option: CcfOptionText) => option.name === one.optionName && (option.textEn === one.valueEn || (wordless && option.textEn.trim() === ""));
    // A value that is the setting's own name says that the thing is fitted.
    const fitted = (one.valueEn ?? "") !== "" && one.valueEn === (named ? one.titleEn : one.groupTitleEn);
    const value = fitted ? raised(T("встановлено")) : (wordless ? unnamed(one.parameter, one.optionName ?? "") : null) ?? (configText(one.valueEn, one.valueRu) || one.hex || "—");
    const row: ConfigRow = {
      key,
      title,
      value,
      // As the prototype lists them: the options SDD names in words, and the one the car holds.
      options: choices
        .filter((option) => option.textEn.trim() !== "" || isHeld(option))
        .map((option) => ({
          text: option.textEn.trim() !== "" ? configText(option.textEn, option.textRu) : (unnamed(one.parameter, option.name) ?? option.name),
          current: isHeld(option),
        }))
        .filter((option, at, all) => all.findIndex((other) => other.text === option.text && other.current === option.current) === at),
    };
    const group = groups.find((known) => known.key === one.group);
    if (group) group.rows.push(row);
    else groups.push({ key: one.group, title: configText(one.groupTitleEn, one.groupTitleRu) || one.group, solo: false, rows: [row] });
  }
  for (const group of groups) {
    const [first] = group.rows;
    group.solo = group.rows.length === 1 && (first.title === group.title || byUs.has(first.key));
  }
  // One without a heading stands before the groups that have one: after them it reads as one of the group above.
  return [...groups.filter((group) => group.solo), ...groups.filter((group) => !group.solo)];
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
