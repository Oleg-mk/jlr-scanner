import blockNames from "./blocks.json";
import codeWords from "./codes.json";
import type { DtcSummary, FaultRecords, ModuleReadSnapshot, ModuleSurveyEntry } from "./contracts.generated";
import { isTold } from "./faultTimes";
import { LINES, lineName, ROUTE_NAME } from "./lines";
import { wording } from "./proceduresView";
import reasonWords from "./reasons.json";
import { isAsked, isBehindGateway, lineOf, type FaultCauses, type Named, type SessionState } from "./session";
import { fromData, language, said, T, W, type Wording } from "./words";

/**
 * What the pages show of a session: every block with its state, its codes and
 * its kilometres. It is worked out anew from the core's answers each time and
 * decides nothing the core has decided: whether a block is fitted is the
 * configuration's word, whether a code is there is the block's.
 */

export type BlockState =
  | "ok"
  | "codes"
  | "okout"
  | "mute"
  | "must"
  | "in"
  | "out"
  | "unk"
  | "unseen"
  | "bus"
  | "fail"
  | "gate"
  | "notread"
  | "now"
  | "pending";

export type FaultState = "active" | "stored" | "historic";

export interface Fault {
  block: string;
  code: string;
  text: string;
  means: string | null;
  /** What may be wrong where the block keeps it (ADR-0054): empty where the data has no word of it. */
  causes: string[];
  todo: string | null;
  state: FaultState;
  /** The status byte the block gave with it; a block of the old serial line gives none. */
  status: number | null;
  /** What the block keeps with it: when it came, when it was there last, how often (ADR-0052). */
  kept: FaultRecords | null;
}

/** There is more to read of the code than its line: the row opens. */
export const isExplained = (fault: Fault): boolean => fault.means !== null || fault.causes.length > 0 || fault.todo !== null || isTold(fault.kept);

/** A code is known by its place among its block's. */
export const keyOfFault = (fault: Fault, among: readonly Fault[]): string =>
  `${fault.block}|${fault.code}|${among.filter((one) => one.block === fault.block).indexOf(fault)}`;

export interface Block {
  id: string;
  name: string;
  line: string;
  /** The pins it is asked through, where it is asked. */
  route: string | null;
  fit: "mandatory" | "optional" | "dealer" | null;
  presence: "in" | "out" | null;
  /** The row of the configuration that says so, in our words. */
  because: string | null;
  state: BlockState;
  codes: Fault[];
  mileage: { value: number; unit: string; compared: boolean } | null;
  /** The gateway in front of it, where a button reads it and not the check. */
  gateway: string | null;
  /** It was read through its gateway. */
  viaGateway: boolean;
  gatewaySilent: boolean;
  /** Its answer may be the gateway's own: the part numbers did not tell them apart (2026-12-22). */
  mayBeGateway?: boolean;
  /** Why it is not read yet. */
  why: string;
}

export interface View {
  named: Named;
  blocks: Block[];
  faults: Fault[];
  /** The routes on which nobody answered. */
  quiet: string[];
  known: number;
  asked: number;
  now: Block | null;
  /** The kilometres most blocks agree on, and how many do. */
  mileage: { value: number; unit: string; same: number } | null;
}

export const ANSWER: Record<BlockState, string> = {
  ok: W("відповідає, кодів немає"),
  codes: W("відповідає, є коди"),
  okout: W("відповідає, хоча за конфігурацією не встановлено"),
  mute: W("відповідає, але кодів не показує"),
  must: W("не відповідає"),
  in: W("за конфігурацією встановлено — не відповідає"),
  out: W("не відповідає — як і очікувалось"),
  unk: W("не відповідає — наявність не визначено"),
  unseen: W("шлюз не бачить його у своїй мережі"),
  bus: W("не відповідає — мовчить {line}"),
  fail: W("прочитати не вдалося"),
  gate: W("за шлюзом — читається окремо"),
  notread: W("поки не читаємо"),
  now: W("опитую зараз"),
  pending: W("ще не опитано"),
};

/** The states of a block that is there and spoke. */
export const ANSWERED: ReadonlySet<BlockState> = new Set(["ok", "codes", "okout", "mute"]);
/** Those of one that was asked and stayed silent; one its gateway does not see was not asked. */
export const SILENT: ReadonlySet<BlockState> = new Set(["must", "in", "out", "unk", "bus"]);

const NAMES = blockNames.names as unknown as Record<string, Wording>;
const NAMES_ON = blockNames.onOneCar as unknown as Record<string, Record<string, Wording>>;
const REASONS = reasonWords as unknown as Record<string, Wording>;
const CODES = codeWords as unknown as Record<string, { block: string; text: Wording; means?: Wording; todo?: Wording }>;

/** A block's name in our words; one we have none for keeps the data's. */
export function blockName(car: string, entry: ModuleSurveyEntry): string {
  const ours = NAMES_ON[car]?.[entry.ecuFamily] ?? NAMES[entry.ecuFamily];
  if (ours !== undefined) return said(ours);
  return fromData(entry.names, {}, entry.names.eng ?? entry.name) ?? T("Блок {id}", { id: entry.ecuFamily });
}

/** A block's name by its letters: as the car's list has it, or ours where the car's list has no such block. */
export function nameOfBlock(view: View, id: string): string {
  return view.blocks.find((block) => block.id === id)?.name ?? ourName(view.named.car.key, id) ?? T("Блок {id}", { id });
}

/** A block's letters with its name, for who stops over them where the name does not stand beside. */
export const hintOf = (view: View, id: string): string => `${id} — ${nameOfBlock(view, id)}`;

/** Our own name of a block of that car; none where we have none. */
export function ourName(car: string, id: string): string | null {
  const ours = NAMES_ON[car]?.[id] ?? NAMES[id];
  return ours === undefined ? null : said(ours);
}

/** The status byte of a code; a K-line block has none, it says only whether the code is there. */
function statusOf(code: DtcSummary): number | null {
  const status = Number.parseInt(code.status, 16);
  return (code.present ?? null) !== null || Number.isNaN(status) ? null : status;
}

/** Bit 0 of the status: the test fails now; bit 3: it has been confirmed; else it is history. */
function faultState(code: DtcSummary): FaultState {
  if (code.present !== undefined && code.present !== null) return code.present ? "active" : "stored";
  const status = statusOf(code) ?? 0;
  return status & 0x01 ? "active" : status & 0x08 ? "stored" : "historic";
}

export function faultsOf(
  block: string,
  codes: readonly DtcSummary[],
  records: readonly FaultRecords[] = [],
  causes: FaultCauses = new Map(),
): Fault[] {
  return codes.map((code) => {
    const name = code.failureType === "" ? code.code : `${code.code}-${code.failureType}`;
    const ours = CODES[name]?.block === block ? CODES[name] : undefined;
    const text = ours ? said(ours.text) : fromData(code.descriptionTexts, code.descriptionDataTexts, code.description);
    return {
      block,
      code: name,
      text: text ?? T("Опису цього коду поки немає"),
      means: ours?.means ? said(ours.means) : null,
      causes: (causes.get(`${block} ${name}`) ?? []).map((one) => wording(one, language())),
      todo: ours?.todo ? said(ours.todo) : null,
      state: faultState(code),
      status: statusOf(code),
      kept: records.find((one) => one.ecuFamily === block && one.code === code.code && one.failureType === code.failureType) ?? null,
    };
  });
}

const PLANNED: Record<string, string> = {
  SUB_MOST: W("MOST зі старою адресацією — у планах"),
  KW2000STAR: W("K-line, протокол KWP2000* — у планах"),
  KW2000STAR_PIN8: W("K-line, протокол KWP2000* — у планах"),
  ROSCO: W("K-line, протокол ROSCO — у планах"),
  ISO: W("K-line старих Jaguar — у планах"),
  CAN_HS_NVJCOM: W("шина NVJCOM — у планах"),
  CAN_HS_ISO14229: W("CAN старих Jaguar — у планах"),
  SCP: W("шина SCP — у планах"),
  D2B: W("шина D2B — у планах"),
};

function whyNotRead(entry: ModuleSurveyEntry): string {
  // The engine is known before a block is asked: what is left to wait for is a sign no page asks for, or an engine the data have no word for.
  if (entry.applicability === "INSUFFICIENT_CONTEXT") return T("дані не кажуть, яка його адреса на цьому авто");
  if (entry.wake) return T("спершу будиться через {block}", { block: entry.wake.module });
  return T(PLANNED[lineOf(entry)] ?? W("ця лінія — у планах"));
}

function answerOf(entry: ModuleSurveyEntry, read: ModuleReadSnapshot | undefined, presence: Block["presence"], bus: boolean): BlockState {
  if (read === undefined) return "pending";
  if (read.state === "SUCCEEDED") {
    if (presence === "out") return "okout";
    if (read.negativeResponse !== null) return "mute";
    return read.dtcs.length > 0 ? "codes" : "ok";
  }
  if (read.error?.category !== "NO_RESPONSE_FROM_ECU") return "fail";
  if (bus) return "bus";
  if (entry.fitment === "mandatory") return "must";
  return presence ?? "unk";
}

const FITS = ["mandatory", "optional", "dealer"] as const;

export function viewOf(state: SessionState): View | null {
  const { named, stage, order, configuration, answers, behind } = state;
  if (named === null || stage < 2) return null;
  const said_ = new Map((configuration?.presence ?? []).map((one) => [one.ecuFamily, one]));
  const readings = new Map((state.mileage?.readings ?? []).filter((one) => one.kind === "CURRENT").map((one) => [one.ecuFamily, one]));
  const listened = stage === 3 || (state.doing !== "configuration" && state.doing !== "blocks");
  const quiet = listened ? state.quiet.map((one) => one.route) : [];
  const passed = new Set(order.slice(0, stage === 3 ? order.length : state.asked).map((entry) => entry.ecuFamily));

  const blocks = order.map((entry): Block => {
    const id = entry.ecuFamily;
    const verdict = said_.get(id);
    const presence = verdict?.verdict === "FITTED" ? "in" : verdict?.verdict === "NOT_FITTED" ? "out" : null;
    const cause = verdict?.causes.map((one) => REASONS[`${one.parameter}=${one.option}`]).find((words) => words !== undefined);
    const gateway = isBehindGateway(entry) ? (entry.gateway?.gatewayFamily ?? null) : null;
    const through = gateway === null ? undefined : behind.get(id);
    const block: Block = {
      id,
      name: blockName(named.car.key, entry),
      line: lineOf(entry),
      route: entry.backendRoute,
      fit: FITS.find((fit) => fit === entry.fitment) ?? null,
      presence,
      because: cause ? said(cause) : null,
      state: "pending",
      codes: [],
      mileage: null,
      gateway,
      viaGateway: through !== undefined && through.outcome !== "GATEWAY_SILENT",
      gatewaySilent: through?.outcome === "GATEWAY_SILENT",
      why: "",
    };
    const reading = readings.get(id);
    if (reading && reading.number !== null) {
      block.mileage = { value: reading.number, unit: reading.unit ?? "", compared: reading.difference !== null };
    }
    if (state.now?.block === id || state.gateway?.snapshot?.current === id) return { ...block, state: "now" };
    if (gateway !== null) {
      if (through === undefined || through.outcome === "GATEWAY_SILENT") return { ...block, state: passed.has(id) ? "gate" : "pending" };
      if (through.outcome === "NOT_LISTED" || through.outcome === "NOT_PASSED_ON") return { ...block, state: "unseen" };
      if (through.outcome === "ANSWERED") {
        block.codes = faultsOf(id, through.read.dtcs, state.records, state.faultCauses);
        return { ...block, mayBeGateway: !through.toldApart, state: answerOf(entry, through.read, presence, false) };
      }
      return { ...block, state: through.outcome === "FAILED" ? "fail" : entry.fitment === "mandatory" ? "must" : (presence ?? "unk") };
    }
    if (!isAsked(entry)) return { ...block, state: passed.has(id) ? "notread" : "pending", why: whyNotRead(entry) };
    const read = answers.get(id);
    if (read?.state === "SUCCEEDED") block.codes = faultsOf(id, read.dtcs, state.records, state.faultCauses);
    return { ...block, state: answerOf(entry, read, presence, entry.backendRoute !== null && quiet.includes(entry.backendRoute)) };
  });

  const rank: Record<FaultState, number> = { active: 0, stored: 1, historic: 2 };
  return {
    named,
    blocks,
    faults: blocks.flatMap((block) => block.codes).sort((a, b) => rank[a.state] - rank[b.state]),
    quiet,
    known: blocks.length,
    asked: passed.size,
    now: blocks.find((block) => block.state === "now") ?? null,
    mileage: agreed(blocks),
  };
}

/** The number most blocks hold; of two held alike, the higher. */
function agreed(blocks: Block[]): View["mileage"] {
  const held = new Map<string, { value: number; unit: string; same: number }>();
  for (const { mileage } of blocks) {
    if (mileage === null || !mileage.compared) continue;
    const key = `${mileage.value} ${mileage.unit}`;
    const one = held.get(key) ?? { value: mileage.value, unit: mileage.unit, same: 0 };
    held.set(key, { ...one, same: one.same + 1 });
  }
  return [...held.values()].sort((a, b) => b.same - a.same || b.value - a.value)[0] ?? null;
}

/** The line a silent block is told by: the pins it was asked through. */
export const routeName = (route: string | null): string => (route === null ? "" : (ROUTE_NAME[route] ?? route));

export function answerText(block: Block): string {
  if (block.state === "unseen") return T("{gateway} не бачить його у своїй мережі", { gateway: block.gateway ?? "" });
  if (block.state === "gate") {
    return block.gatewaySilent
      ? T("{gateway} не відповів, тому блок не прочитано", { gateway: block.gateway ?? "" })
      : T("за шлюзом {gateway}: він передає запит далі лише за командою. Читається окремо, кнопкою під цією лінією.", {
          gateway: block.gateway ?? "",
        });
  }
  if (block.state === "notread") return T("поки не читаємо: {why}", { why: block.why });
  const answer = T(ANSWER[block.state], { line: routeName(block.route) });
  return block.mayBeGateway ? `${answer} · ${T("коди могли прийти від самого шлюзу {gateway}", { gateway: block.gateway ?? "" })}` : answer;
}

/** Whether the block is on the car, and who says so. */
export function presenceText(block: Block, read: boolean): string {
  if (block.fit === "mandatory") return T("обов’язковий");
  if (block.presence === "in") return T("встановлено — за конфігурацією");
  if (block.presence === "out") {
    return T("не встановлено — за конфігурацією") + (block.because === null ? "" : ` (${block.because})`);
  }
  if (block.fit === "dealer") return T("встановлює дилер");
  return read ? T("не визначено") : T("не визначено — конфігурацію не прочитано");
}

/** The lines that hold blocks, in the drawing's order. */
export function linesOf(blocks: Block[]): string[] {
  const order = Object.keys(LINES);
  const there = [...new Set(blocks.map((block) => block.line))];
  return there.sort((a, b) => (order.indexOf(a) + 1 || 99) - (order.indexOf(b) + 1 || 99));
}

export { lineName };

export const blockTitleOf = (block: Block): string => `${block.id} — ${block.name}`;

// ---------------------------------------------------------------- the battery at the connector

/** SDD's low band ends at 11.6 V; the plate goes when the rail is back a tenth above it. */
export const LOW_VOLTS = 11.6;
const BACK_VOLTS = 11.7;

/**
 * The lowest reading since the battery went low, or none while it is not.
 * Two readings in a row make it low: starting an engine pulls one down by
 * itself.
 */
export function lowBattery(millivolts: number[]): number | null {
  let low: number | null = null;
  let before: number | null = null;
  for (const reading of millivolts) {
    const volts = Math.round(reading / 100) / 10;
    if (low !== null) low = volts >= BACK_VOLTS ? null : Math.min(low, volts);
    else if (volts < LOW_VOLTS && before !== null && before < LOW_VOLTS) low = Math.min(before, volts);
    before = volts;
  }
  return low;
}
