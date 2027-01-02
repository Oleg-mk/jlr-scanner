import type { Car } from "./cars";
import type { ModuleSurveyEntry } from "./contracts.generated";
import type { Offers } from "./course";
import { enginesOf, type Engine } from "./engines";
import { CLUSTER } from "./mileageTable";
import { T } from "./words";

/** What is wrong with a digital model, by the core's own numbers of it; every number between is a set of faults of its own. */
export const HEALTHY = 0;
export const LAST_FAULTS = 979;
/** On what ground it was driven (ADR-0068), and every other model on roads alone: counters that were erased and begun anew, and one that saw mud, sand and rocks. */
export const ERASED_COUNTERS = 980;
export const ROUGH_GROUND = 981;
/** The timing chain of its engine has stretched farther than it may (ADR-0067). */
export const STRETCHED_CHAIN = 982;
/** What its alarm remembers (ADR-0065), of every other model nothing: two weeks of a switch that takes a closed bonnet for an open one, and one night. */
export const BONNET_SWITCH = 983;
export const NIGHT_OF_ALARMS = 984;
/** It is dressed for a sale (ADR-0062): its panel shows less than its other blocks count, over a crash, and its codes were erased just now. */
export const DRESSED = 985;
/**
 * What its airbags' block remembers (ADR-0060): nothing, for it came out of another car; two crashes; one the airbags were not
 * needed for; and one they were.
 */
export const ANOTHERS_AIRBAGS = 986;
export const TWICE_CRASHED = 987;
export const STRUCK = 988;
export const CRASHED = 989;
/** A clutch of its gearbox does not take hold: the fourth gear and the fifth do not engage. */
export const SLIPPING_GEARBOX = 990;
/** Its engine has still to try the catalyst and warns, and is driven until it has; and a tank with too much of the fluid in it. */
export const WARNS_OF_ADBLUE = 991;
export const ADBLUE_OVERFULL = 992;
/** Air gets into its engine past the meter, and shows at idle; and one short of fuel, which shows where it burns the most. */
export const SUCKS_AIR = 993;
export const SHORT_OF_FUEL = 994;
/** Its gearbox has still to learn, and is driven until it has; and one with a clutch past its limit. */
export const YOUNG_GEARBOX = 995;
export const WORN_GEARBOX = 996;
export const MISFIRING = 997;
export const SLOW_ENGINE = 998;
export const SILENT_LINE = 999;
export const isFaults = (scenario: number): boolean => scenario > HEALTHY && scenario <= LAST_FAULTS;

/** Fewer blocks than three on a line are those blocks and not the line. */
export const LINE_BLOCKS = 3;
export const isEngineBlock = (block: ModuleSurveyEntry): boolean => block.ecuFamily === "PCM" || block.ecuFamily === "ECM";

/** What this car can show of a car that is not well, beside its faults. */
export interface Shows {
  misfire: boolean;
  gearbox: boolean;
  gears: boolean;
  mixture: boolean;
  chain: boolean;
  adblue: boolean;
  crashes: boolean;
  alarm: boolean;
  terrain: boolean;
  dressed: boolean;
  slow: boolean;
  silent: boolean;
}

/** The digital model: which car it stands for, and the hands a person has on it. */
export interface Model {
  car: Car;
  /** A model has its engine from the start: its check does not stop to ask for one (2026-12-28). */
  engine: Engine | null;
  ignition: boolean;
  scenario: number;
  /** The last set of faults that was chosen, to go back to from another trouble. */
  faults: number;
  lowBattery: boolean;
  /** Known once its blocks are: until then what it is asked to show, it is taken to. */
  shows: Shows | null;
}

/** The blocks of a car dressed for a sale that nobody thought of: they go on counting what it has truly gone. */
const FORGOTTEN = ["TCM", "BCM", "CJB"];

/** The first of its engines SDD has a word for: without one the engine's own block could not be read. */
export function firstEngineOf(car: Car): Engine | null {
  const engines = enginesOf(car);
  return engines.find((engine) => engine.kind !== null) ?? engines[0] ?? null;
}

export function showsOf(asked: ModuleSurveyEntry[], offers: Offers): Shows {
  const engine = asked.some(isEngineBlock);
  return {
    misfire: engine && offers.misfireOffer === "READY",
    gearbox: offers.gearboxOffer === "READY",
    gears: offers.gearboxOffer === "READY" && offers.gearsOffer,
    mixture: engine && offers.fuelTrimOffer === "READY",
    chain: engine && offers.chainOffer === "READY",
    adblue: engine && offers.adblueOffer === "READY",
    crashes: offers.crashOffer === "READY",
    alarm: offers.alarmOffer === "READY",
    terrain: offers.terrainOffer === "READY",
    dressed: asked.some(({ ecuFamily }) => ecuFamily === CLUSTER) && asked.some(({ ecuFamily }) => FORGOTTEN.includes(ecuFamily)),
    slow: engine,
    silent: asked.filter((block) => block.backendRoute === "ms-can").length >= LINE_BLOCKS,
  };
}

export function canShow(scenario: number, shows: Shows | null): boolean {
  if (shows === null || isFaults(scenario) || scenario === HEALTHY) return true;
  if (scenario === DRESSED) return shows.dressed;
  if (scenario === YOUNG_GEARBOX || scenario === WORN_GEARBOX) return shows.gearbox;
  if (scenario === SLIPPING_GEARBOX) return shows.gears;
  if (scenario === SUCKS_AIR || scenario === SHORT_OF_FUEL) return shows.mixture;
  if (scenario === STRETCHED_CHAIN) return shows.chain;
  if (scenario === WARNS_OF_ADBLUE || scenario === ADBLUE_OVERFULL) return shows.adblue;
  if (scenario >= ANOTHERS_AIRBAGS && scenario <= CRASHED) return shows.crashes;
  if (scenario === NIGHT_OF_ALARMS || scenario === BONNET_SWITCH) return shows.alarm;
  if (scenario === ROUGH_GROUND || scenario === ERASED_COUNTERS) return shows.terrain;
  return scenario === MISFIRING ? shows.misfire : scenario === SLOW_ENGINE ? shows.slow : shows.silent;
}

/** What is wrong with it, as its page, its plate and its report say it. */
export function troubleOf({ scenario }: Model): string {
  if (scenario === HEALTHY) return T("Справне авто");
  if (scenario === MISFIRING) return T("Пропуски запалювання");
  if (scenario === SUCKS_AIR) return T("Підсмоктується повітря");
  if (scenario === SHORT_OF_FUEL) return T("Бракує палива");
  if (scenario === STRETCHED_CHAIN) return T("Розтягнутий ланцюг ГРМ");
  if (scenario === WORN_GEARBOX) return T("Зношений фрикціон коробки");
  if (scenario === YOUNG_GEARBOX) return T("Коробка ще вчиться");
  if (scenario === SLIPPING_GEARBOX) return T("Четверта передача не вмикається");
  if (scenario === WARNS_OF_ADBLUE) return T("Попередження про AdBlue");
  if (scenario === ADBLUE_OVERFULL) return T("Переповнений бак AdBlue");
  if (scenario === DRESSED) return T("Скручений пробіг");
  if (scenario === CRASHED) return T("Аварія з подушками");
  if (scenario === STRUCK) return T("Удар без подушок");
  if (scenario === TWICE_CRASHED) return T("Дві аварії");
  if (scenario === ANOTHERS_AIRBAGS) return T("Блок подушок від іншого авто");
  if (scenario === NIGHT_OF_ALARMS) return T("Сигналізація вночі");
  if (scenario === BONNET_SWITCH) return T("Датчик капота");
  if (scenario === ROUGH_GROUND) return T("Їздило бездоріжжям");
  if (scenario === ERASED_COUNTERS) return T("Стерті лічильники бездоріжжя");
  if (scenario === SLOW_ENGINE) return T("Двигун відповідає довго");
  if (scenario === SILENT_LINE) return T("Мовчить лінія {line}", { line: "MS-CAN" });
  return T("Несправності №{n}", { n: scenario });
}
