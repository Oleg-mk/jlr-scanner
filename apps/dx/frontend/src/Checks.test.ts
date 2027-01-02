import { beforeEach, describe, expect, it } from "vitest";
import { ageText, batteryOf, gradeOf, typeOf } from "./batteryView";
import { configOf, configText, softwareOf } from "./configView";
import type { MileageReading, MileageSurveySnapshot } from "./contracts.generated";
import { mileageOf } from "./mileageTable";
import { batteryRead, block as entry, CONFIGURATION, charge, compared, part, passportRead, setting } from "./test/fake";
import type { Block } from "./view";
import { setLanguage, type Language } from "./words";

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

describe("the configuration", () => {
  const read = {
    ...CONFIGURATION,
    readings: [
      setting("AUDIO_UNIT", ["Audio player", "Проигрыватель"], ["Audio player", "Проигрыватель"], {
        options: [
          { name: "NONE", textEn: "Not fitted", textRu: "Не установлен" },
          { name: "AUDIO_UNIT_OPTION", textEn: "Audio player", textRu: "Проигрыватель" },
        ],
      }),
      setting("AMP", ["Audible mislock feedback", "Звуковой сигнал"], ["Audio 'premium sound' 5 x 130 watts, 12 speakers", "Премиум, 12 динамиков"], {
        options: [{ name: "AMP_OPTION", textEn: "Audio 'premium sound' 5 x 130 watts, 12 speakers", textRu: "Премиум" }],
        group: "SOUND",
        groupTitleEn: "Audio visual - 2",
        groupTitleRu: "Аудио и видео — 2",
      }),
      // A parameter with no title of its own is named by its group.
      setting("RADIO", ["", ""], ["Australia", "Австралия"], {
        options: [{ name: "RADIO_OPTION", textEn: "Australia", textRu: "Австралия" }, { name: "UNDEFINED", textEn: "Undefined", textRu: "" }],
        group: "SOUND",
        groupTitleEn: "Audio visual - 2",
        groupTitleRu: "Аудио и видео — 2",
      }),
      // What SDD's editor does not show, a text, the VIN and what is read from it, and a row with no choice are not on the page.
      setting("HIDDEN", ["Hidden", "Скрытый"], ["x", "x"], { display: false, options: [{ name: "A", textEn: "a", textRu: "a" }] }),
      setting("PARAM_CCF_VIN_BODY_STYLE", ["Body style", "Кузов"], ["Saloon", "Седан"], { options: [{ name: "SALOON", textEn: "Saloon", textRu: "Седан" }] }),
      setting("NAME", ["Name", "Имя"], ["x", "x"], { kind: "ASCII", options: [{ name: "A", textEn: "a", textRu: "a" }] }),
      setting("UNSET", ["Unset", "Не задано"], ["Undefined", "Не определено"], { options: [{ name: "UNDEFINED", textEn: "Undefined", textRu: "Не определено" }] }),
      setting("PARAM_EUCD_CCF_BATTERY", ["", ""], ["Fitted", "Установлен"], { groupTitleEn: "", groupTitleRu: "", options: [{ name: "A", textEn: "Fitted", textRu: "Установлен" }] }),
    ],
  };

  it("shows what SDD's editor shows, by group, in our words, and never the VIN", () => {
    const groups = configOf(read);
    expect(groups.map((group) => [group.title, group.solo, group.rows.map((row) => [row.title, row.value])])).toEqual([
      ["Програвач", true, [["Програвач", "Встановлено"]]],
      [
        "Аудіо й відео — 2",
        false,
        [
          ["Звуковий сигнал незамкнених дверей", "Преміальна аудіосистема, 5 × 130 Вт, 12 динаміків"],
          ["Аудіо й відео — 2", "Австралія"],
        ],
      ],
    ]);
    expect(groups[0].rows[0].options).toEqual([
      { text: "Не встановлено", current: false },
      { text: "Програвач", current: true },
    ]);
  });

  it("says a value SDD gives no words in ours, where the configuration's causes have them", () => {
    const groups = configOf({
      ...CONFIGURATION,
      readings: [
        setting("PARAM_CCF_EUCD_AIR_CONDITION_REAR", ["Rear air conditioning", "Задний кондиционер"], ["REAR_AIRCON", "REAR_AIRCON"], {
          optionName: "REAR_AIRCON",
          options: [
            { name: "N_REAR_AIRCON", textEn: "", textRu: "" },
            { name: "REAR_AIRCON", textEn: "", textRu: "" },
            { name: "AUX", textEn: "", textRu: "" },
          ],
        }),
      ],
    });
    const [row] = groups[0].rows;
    expect(row.value).toBe("Встановлено");
    // The options with no words are left out of the list, but for the one the car holds.
    expect(row.options).toEqual([{ text: "Встановлено", current: true }]);
    // What SDD has in words stands as it is: a unit keeps its small letter.
    const unit = setting("UNIT", ["Unit", "Единица"], ["x/y", "x/y"], { options: [{ name: "XY", textEn: "x/y", textRu: "x/y" }] });
    expect(configOf({ ...CONFIGURATION, readings: [unit] })[0].rows[0]).toMatchObject({ value: "x/y", options: [{ text: "x/y" }] });
  });

  it("says a value in words though another of its name has SDD's own, and lists the name once (2027-01-02)", () => {
    const named = { name: "REAR_AIRCON", textEn: "Rear air conditioning", textRu: "Задний кондиционер" };
    const options = [{ name: "N_REAR_AIRCON", textEn: "Without rear air conditioning", textRu: "" }, named, named, { name: "REAR_AIRCON", textEn: "", textRu: "" }];
    const held = (value: string) =>
      configOf({
        ...CONFIGURATION,
        readings: [setting("PARAM_CCF_EUCD_AIR_CONDITION_REAR", ["Rear air conditioning", "Задний кондиционер"], [value, value], { optionName: "REAR_AIRCON", options })],
      })[0].rows[0];
    expect(held("REAR_AIRCON").value).toBe("Встановлено");
    expect(held("Rear air conditioning").value).toBe("Встановлено");
    expect(held("Rear air conditioning").options.map((one) => one.current)).toEqual([false, true]);
  });

  it("says a year and a number that SDD has as a name alone", () => {
    const named = (parameter: string, title: string, name: string) =>
      setting(parameter, [title, title], [name, name], { optionName: name, options: [{ name, textEn: "", textRu: "" }] });
    const said = (name: string) => configOf({ ...CONFIGURATION, readings: [named("PARAM_CCF_MODEL_YEAR", "Model year", name)] })[0].rows[0].value;
    expect(["MY201400", "MY201450", "MY2014", "NUM_03", "PATTERN_X"].map(said)).toEqual(["2014", "2014,5", "2014", "3", "PATTERN_X"]);
    // Kilometres to a service, the seconds a lamp stays on, and a tyre.
    expect(["26K", "DELAY_30S", "15_SECS", "HOMESAFE_LIGHTING_90", "235_60_R18", "225_50_R17_V_AS"].map(said)).toEqual([
      "26 000 км",
      "30 с",
      "15 с",
      "90 с",
      "235/60 R18",
      "225/50 R17 V AS",
    ]);
  });

  it("says the two bytes of one number once, and calls them what they are: a distance and a time between services (2027-01-02)", () => {
    const byte = (parameter: string, title: string, group: string, name: string) =>
      setting(parameter, [title, title], [name, name], { group, groupTitleEn: title, groupTitleRu: title, optionName: name, options: [{ name, textEn: "", textRu: "" }] });
    // As a real XE of 2016 holds them: SDD calls the first two a distance recorded.
    const readings = (second: string) => [
      byte("PARAM_CCF_SERV_INT_KM_MSB", "Instrument cluster record distance 1", "A", "26K"),
      byte("PARAM_CCF_SERV_INT_KM_LSB", "Instrument cluster record distance 2", "B", second),
      byte("PARAM_CCF_IPK_REC_SERV_FUEL_1", "Instrument cluster service fuel 1", "C", "365"),
      byte("PARAM_CCF_IPK_REC_SERV_FUEL_2", "Instrument cluster service fuel 2", "D", "365"),
    ];
    const said = (second: string) => configOf({ ...CONFIGURATION, readings: readings(second) }).map((group) => [group.solo, ...group.rows.map((row) => `${row.title}: ${row.value}`)]);
    const time = [true, "Час між обслуговуваннями: 365 днів"];
    expect(said("26K")).toEqual([[true, "Пробіг між обслуговуваннями: 26 000 км"], time]);
    // Bytes of two numbers are no number of ours: they stay as SDD has them.
    expect(said("16K")).toEqual([[true, "Записаний пробіг на панелі приладів 1: 26 000 км"], [true, "Записаний пробіг на панелі приладів 2: 16 000 км"], time]);
  });

  it("calls a setting by what it is where SDD has the group's name alone, and puts none under another group's heading (2027-01-02)", () => {
    const of = (group: string, groupTitle: string, parameter: string, title: string, value: string) =>
      setting(parameter, [title, title], [value, value], { group, groupTitleEn: groupTitle, groupTitleRu: groupTitle, optionName: "ONE", options: [{ name: "ONE", textEn: value, textRu: value }] });
    const readings = [
      of("TOW", "TRAILER/TOWING.", "PARAM_CCF_TOW_BALL", "Tow ball.", "Fitted"),
      of("TOW", "TRAILER/TOWING.", "PARAM_CCF_TOWING_ENG_COOLING_FAN", "", "One cooling fan"),
      of("TYRES", "TIRE PRESSURE MONITORING", "PARAM_CCF_SPARE_WHEEL", "Spare wheel", "No"),
      of("HAND", "Drive type", "PARAM_CCF_HAND_OF_DRIVE", "", "Left hand drive"),
    ];
    setLanguage("en");
    const said = configOf({ ...CONFIGURATION, readings }).map((group) => [group.solo ? "" : group.title, ...group.rows.map((row) => `${row.title}: ${row.value}`)]);
    setLanguage("uk");
    expect(said).toEqual([
      ["", "Steering wheel side: Left hand drive"],
      ["TRAILER/TOWING.", "Tow ball.: Fitted", "Engine cooling fan: One cooling fan"],
      ["TIRE PRESSURE MONITORING", "Spare wheel: No"],
    ]);
  });

  it("names an engine that SDD has as a name alone, as a real Discovery 4 says its own (2027-01-02)", () => {
    const named = (name: string) =>
      setting("PARAM_CCF_ENGINE_TYPE_FAMILY", ["Engine type", "Тип двигателя"], [name, name], { optionName: name, options: [{ name, textEn: "", textRu: "" }] });
    const said = (name: string) => configOf({ ...CONFIGURATION, readings: [named(name)] })[0].rows[0].value;
    expect(["AJ133_50", "AJ126_30", "LIONV6_30", "DW12C_2_2L", "V6SC", "200D"].map(said)).toEqual([
      "AJ133 5,0 л",
      "AJ126 3,0 л",
      "Lion V6 3,0 л",
      "DW12C 2,2 л",
      "V6 з нагнітачем",
      "AJ200D 2,0 л",
    ]);
  });

  it("says SDD's own English and Russian where those are chosen", () => {
    const said = (tongue: Language) => {
      setLanguage(tongue);
      return configText("Audio player", "Проигрыватель");
    };
    expect([said("uk"), said("en"), said("ru")]).toEqual(["Програвач", "Audio player", "Проигрыватель"]);
    // A text we have no words for stays SDD's English in the Ukrainian window.
    // A note the translator of SDD left in a text is not a part of it.
    setLanguage("ru");
    expect(configText("With iPod", "с поддержкой Reviewer preferential term changeiPod в блоке")).toBe("с поддержкой iPod в блоке");
    setLanguage("uk");
    expect(configText("Amplifier", "Усилитель")).toBe("Amplifier");
  });

  it("sets each answered block's software against JLR's catalogue, and names the newer assemblies of its base", () => {
    const passports = passportRead(
      [
        part("PCM", "0xF113", "AH22-12A650-AB", { catalogue: compared("AGREES", "AH22-12A650-AB", "Assembly") }),
        part("PCM", "0xF188", "AH22-14C204-ZZ", { catalogue: compared("DIFFERS", "AH22-14C204-AA", "Strategy") }),
        part("ABS", "0xF113", "AH22-2C405-AC", { catalogue: compared("AGREES", "AH22-2C405-AC", "Assembly") }),
        part("TCM", "0xF113", "AH22-7J104-AA"),
      ],
      { PCM: ["AH22-12A650-AA", "AH22-12A650-AB", "AH22-12A650-AC", "AH22-12A650-AD", "AH22-12A650-AE", "BH22-12A650-AA"], ABS: ["AH22-2C405-AC"] },
    );
    const rows = softwareOf(passports, [blk("ABS", "ok"), blk("PCM", "codes"), blk("TCM", "ok")]);
    expect(rows).toEqual([
      { block: "ABS", assembly: "AH22-2C405-AC", software: null, agrees: true, known: 1, later: [] },
      {
        block: "PCM",
        assembly: "AH22-12A650-AB",
        software: "AH22-14C204-ZZ",
        agrees: false,
        known: 6,
        later: ["AH22-12A650-AC", "AH22-12A650-AD", "AH22-12A650-AE"],
      },
    ]);
  });
});
