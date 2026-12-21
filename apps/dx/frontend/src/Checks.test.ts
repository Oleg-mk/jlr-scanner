import { beforeEach, describe, expect, it } from "vitest";
import { ageText, batteryOf, gradeOf, typeOf } from "./batteryView";
import type { MileageReading, MileageSurveySnapshot } from "./contracts.generated";
import { mileageOf } from "./mileageTable";
import { batteryRead, block as entry, charge } from "./test/fake";
import type { Block } from "./view";
import { setLanguage } from "./words";

/** A block as the network's drawing has it. */
const blk = (id: string, state: Block["state"], more: Partial<Block> = {}): Block => ({
  id,
  name: id,
  line: "CAN_HS",
  route: "hs-can",
  fit: "mandatory",
  presence: null,
  because: null,
  state,
  codes: [],
  mileage: null,
  gateway: null,
  viaGateway: false,
  gatewaySilent: false,
  why: "",
  ...more,
});

const reading = (ecuFamily: string, number: number | null, more: Partial<MileageReading> = {}): MileageReading => ({
  ecuFamily,
  identifier: "0xDD01",
  parameter: "Total distance",
  kind: "CURRENT",
  state: "SUCCEEDED",
  value: number === null ? null : String(number),
  unit: "km",
  number,
  raw: number,
  difference: number === null ? null : number - 40413,
  routeId: "hs-can",
  routeValidation: "SOURCE_BACKED",
  rawResponseHex: null,
  negativeResponse: null,
  note: null,
  reason: null,
  ...more,
});

const survey = (readings: MileageReading[], refused: string[] = []): MileageSurveySnapshot => ({
  state: "FINISHED",
  readings,
  planned: readings.length,
  asked: readings.length,
  answered: readings.length,
  highest: 40413,
  highestModule: "BCM",
  unit: "km",
  routeValidation: "SOURCE_BACKED",
  refused: refused.map((ecuFamily) => ({ ecuFamily, reason: "no route" })),
  error: null,
  reportAvailable: true,
});

beforeEach(() => setLanguage("uk"));

describe("the mileage by block", () => {
  it("has a row for every block asked, the cluster first, the farthest numbers next, then those not compared and those with none", () => {
    const blocks = [
      blk("ABS", "ok"),
      blk("BCM", "ok"),
      blk("IPC", "ok"),
      blk("PBM", "ok"),
      blk("HCM", "ok"),
      blk("OCS", "must"),
      blk("RLM", "out", { presence: "out" }),
      blk("VIM", "notread"),
      blk("AAM", "gate", { gateway: "FCDIM" }),
      blk("DDM", "bus"),
    ];
    const table = mileageOf(
      blocks,
      survey(
        [
          reading("ABS", 40413, {
            note: "the same count as 25 other module(s); SDD's data scales it to 4041.3 km for this module; shown as the others read it",
          }),
          reading("BCM", 40413),
          reading("IPC", 14523648, { identifier: "0x61BB", difference: null, note: "its three bytes make 14523648 km one way round and 40413 km the other; no count of other modules says which is right; not compared" }),
          reading("IPC", 40413),
          reading("PBM", 40413 & 0xffff, {
            difference: null,
            note: "equal to the lower part of the count 2 other module(s) hold, as a counter that begins again after 65,535 would be; not compared",
          }),
          reading("HCM", null, { negativeResponse: "RequestOutOfRange" }),
          reading("OCS", null, { state: "FAILED" }),
          reading("RLM", null, { state: "FAILED" }),
          reading("VIM", null, { state: "FAILED" }),
          reading("DDM", null, { state: "FAILED" }),
        ],
        ["AAM"],
      ),
    );
    expect(table.rows.map((row) => [row.block.id, row.kind])).toEqual([
      ["IPC", "num"],
      ["ABS", "scale"],
      ["BCM", "num"],
      ["PBM", "part"],
      ["HCM", "declined"],
      ["OCS", "silent"],
    ]);
    expect(table.rows[1].own).toBe(4041.3);
    expect([table.max, table.agree, table.numbers.length, table.compared.length]).toEqual([40413, 3, 4, 3]);
    // The block a configuration rules out is not there at all; a gateway's and a woken one are not read yet; a silent line's are counted.
    expect([table.notRead, table.quiet]).toEqual([2, 1]);
  });

  it("puts the largest difference first and keeps its sign", () => {
    const table = mileageOf(
      [blk("ABS", "ok"), blk("BCM", "ok"), blk("TCM", "ok")],
      survey([reading("ABS", 40413), reading("BCM", 40413 - 131072), reading("TCM", 40413 - 12)]),
    );
    expect(table.rows.map((row) => [row.block.id, row.diff])).toEqual([
      ["BCM", -131072],
      ["TCM", -12],
      ["ABS", 0],
    ]);
  });

  it("says nothing of a number where no block reported one", () => {
    const table = mileageOf([blk("VIM", "notread")], survey([], ["VIM"]));
    expect([table.rows, table.numbers, table.max, table.notRead]).toEqual([[], [], null, 1]);
  });
});

describe("the battery", () => {
  // The values a car's gateway gave, in the form the core gives them; its body block refused every one.
  const READ = batteryRead([
    charge("BCM", "0x4028", null, { negativeResponse: "RequestOutOfRange" }),
    charge("GWM", "0x4028", "50"),
    charge("GWM", "0x0304", "10.600", { unit: "V" }),
    charge("GWM", "0x4090", "-10.188", { unit: "A" }),
    charge("GWM", "0x4029", "22", { unit: "degC" }),
    charge("GWM", "0x4025", "-13.0", { parameter: "Battery Quiesent Current - Low Range", unit: "mA" }),
    ...Array.from({ length: 15 }, () => charge("GWM", "0x41F6", "0", { unit: "int" })),
    charge("GWM", "0x41EA", "4.875", { unit: "V" }),
    charge("GWM", "0x4020", "0", { unit: null }),
    charge("GWM", "0x4027", "4095", { unit: "Day" }),
    charge("GWM", "0x401C", "14.28", { unit: "x90Ah" }),
    charge("GWM", "0x402E", "85.00", { unit: "Ah" }),
    charge("GWM", "0x4047", "-2.00", { unit: "Ah" }),
    charge("GWM", "0x4058", "23", { unit: null }),
    charge("GWM", "0x41CD", null, { note: "the catalogue records no byte layout for this parameter" }),
  ]);
  const keeps = [entry("GWM", { readableIdentifiers: [{ identifier: "0x4028", parameters: ["state of charge"] }] }), entry("BCM", { readableIdentifiers: [{ identifier: "0x4025", parameters: ["drain"] }] })];

  it("shows each value once, the first block that gave it, in the page's units and with the grade of the three it grades", () => {
    const battery = batteryOf([blk("GWM", "ok"), blk("BCM", "ok")], keeps, READ, 12_400);
    const row = (id: string) => battery.rows.find((one) => one.id === id);
    expect(battery.rows.map((one) => one.id)).toEqual(["4028", "cable", "4090", "4029", "0304", "4025", "41F6", "4058", "4027", "4020", "41EA", "401C", "4047", "402E"]);
    expect([row("4028")?.block, row("4028")?.value, row("4028")?.grade]).toEqual(["GWM", "50\u00a0%", "warn"]);
    expect([row("cable")?.block, row("cable")?.value]).toEqual([null, "12,4 В"]);
    expect(row("4090")?.value).toBe("−10,2\u00a0А");
    expect(row("4025")?.value).toBe("13\u00a0мА");
    expect([row("4025")?.name, row("4025")?.grade]).toEqual(["Витік на стоянці", "good"]);
    expect(row("41F6")?.value).toBe("несправностей немає");
    expect(row("4058")?.value).toBe("номер 23");
    expect([row("4027")?.value, row("4027")?.grade]).toEqual(["4 095\u00a0днів", "warn"]);
    expect(row("401C")?.value).toBe("1 285\u00a0А·год");
    expect(row("4047")?.value).toBe("−2,0\u00a0А·год");
    expect([battery.grade, battery.type, battery.stand]).toEqual(["warn", null, null]);
    expect([battery.has, battery.unread, battery.silent, battery.withheld]).toEqual([true, false, false, false]);
  });

  it("counts the faults a record holds, and names a battery type with its size, and how long the car can stand", () => {
    const read = batteryRead([
      charge("GWM", "0x4028", "86"),
      charge("GWM", "0x4025", "-20.0", { parameter: "Average Vehicle Quiesent Current - Previous 24 Hours (mA)", unit: "mA" }),
      charge("GWM", "0x41F6", "0", { unit: "int" }),
      charge("GWM", "0x41F6", "1", { unit: "int", parameter: "Quiescent relay box fault status - Relay 1 - Stuck open" }),
      // A position is kept beside the faults, and a state named as none is none.
      charge("GWM", "0x41F6", "1", { unit: "int", parameter: "Quiescent relay box fault status - Last confirmed position" }),
      charge("GWM", "0x41F6", "2", { unit: "int", named: "No fault" }),
      // The data name the type; the value stays the number it is.
      charge("GWM", "0x4058", "1", { unit: null, named: "AGM 70Ah 760CCA" }),
    ]);
    const battery = batteryOf([blk("GWM", "ok")], keeps, read, null);
    const row = (id: string) => battery.rows.find((one) => one.id === id);
    expect(row("41F6")?.value).toBe("несправностей: 1");
    expect(row("4025")?.name).toBe("Витік за добу");
    expect(row("4058")?.value).toBe("AGM · 70\u00a0А·год · 760\u00a0CCA");
    expect(battery.type).toEqual({ kind: "AGM", ah: 70, cca: 760 });
    // (86 - 50) % of 70 A·h at 20 mA.
    expect(battery.stand).toBe(52);
    expect(battery.grade).toBe("good");
  });

  it("says why there is nothing: no block keeps it, the one that does is not read yet, stayed silent, or gave none", () => {
    expect(batteryOf([blk("ABS", "ok")], [entry("ABS")], null, null)).toMatchObject({ has: false, rows: [{ id: "cable" }] });
    expect(batteryOf([blk("GWM", "notread")], keeps.slice(0, 1), null, null)).toMatchObject({ has: true, unread: true, silent: false });
    expect(batteryOf([blk("GWM", "must")], keeps.slice(0, 1), null, null)).toMatchObject({ unread: false, silent: true });
    expect(batteryOf([blk("GWM", "ok")], keeps.slice(0, 1), batteryRead([charge("GWM", "0x4028", null, { negativeResponse: "RequestOutOfRange" })]), null)).toMatchObject({
      withheld: true,
      grade: null,
    });
  });

  it("grades by the limits accepted on 2026-12-15, and says an age as a person does", () => {
    expect([gradeOf("4028", 70), gradeOf("4028", 69), gradeOf("4028", 49)]).toEqual(["good", "warn", "bad"]);
    expect([gradeOf("4025", 30), gradeOf("4025", 31)]).toEqual(["good", "warn"]);
    expect([gradeOf("4027", 1826), gradeOf("4027", 1827), gradeOf("4090", 1)]).toEqual(["good", "warn", null]);
    expect(typeOf("Flooded 43Ah 390CCA")).toEqual({ kind: "", ah: 43, cca: 390 });
    expect([ageText(45), ageText(400), ageText(4095)]).toEqual(["1\u00a0міс.", "1\u00a0р. 1\u00a0міс.", "11\u00a0р. 2\u00a0міс."]);
  });
});
