import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";
import { App } from "./App";
import type { GearboxHint, GearboxLesson, GearboxSnapshot, KeptSession } from "./contracts.generated";
import { keptGearbox } from "./course";
import { axisOf, endOfGearbox, factsOf, figuresOf, orderOf, rowsOf, tilesOf } from "./gearboxView";
import { PAGES, type PageId } from "./pages";
import { CarSession, type Pace } from "./session";
import { advice, causes, clutch, complaint, fake, five, gearboxCheck, line, now, wearCheck, type Fake } from "./test/fake";
import { setLanguage } from "./words";

/** «Коробка передач» (ADR-0057; the owner's «Так, будуємо» of 2026-12-28): what the gearbox's own block has had to correct. */
const QUICK: Pace = { watch: 5, follow: 1, askAgain: 5, askFor: 20, volts: 5, restart: 1 };
let session: CarSession;
const checked = async (more: Parameters<typeof fake>[0] = {}): Promise<Fake> => {
  const car = fake({ cable: "ADAPTER_DETECTED", ...more });
  session = new CarSession(car.core, QUICK);
  render(<App session={session} />);
  await screen.findByText(/прочитано \d+/);
  return car;
};
const key = (name: string | RegExp) => screen.getByRole("button", { name });
const menu = (id: PageId) => [...document.querySelectorAll<HTMLElement>(".nav button")][PAGES.findIndex((page) => page.id === id)];
const title = () => document.querySelector(".head h2")?.textContent;
const plain = (text: string | null | undefined) => (text ?? "").replaceAll("\u00a0", " ").replaceAll("\u2060", "");
const said = () => plain(document.querySelector(".spdo")?.textContent);
const heads = () => [...document.querySelectorAll(".headbtns button")].map((one) => one.textContent);
const tiles = () => [...document.querySelectorAll(".stats > .stat")].map((one) => plain(["div", "small", "strong"].map((part) => one.querySelector(part)?.textContent).join(" | ")));
/** A clutch's row: "Фрикціон E | Час наповнення, мс: +61 навчено 12 разів | Тиск наповнення, мбар: … | у нормі". */
const rows = () =>
  [...document.querySelectorAll(".gbrows > li")].map((one) =>
    [one.querySelector(":scope > .sr"), ...one.querySelectorAll(".gbnum"), one.querySelector(":scope > .spmark")]
      .map((part) => plain([...(part?.childNodes ?? [])].map((node) => node.textContent?.trim()).join(" ").trim()))
      .join(" | "),
  );

const WORN = clutch("E", [118, 21], [310, 17]);
const worn = (more: Partial<GearboxSnapshot> = {}) =>
  gearboxCheck({ finding: "OUTSIDE", nearest: null, clutches: five(WORN), outside: [{ clutch: "E", measure: "TIME", value: 118, limit: 100 }], ...more });
const lesson = (more: Partial<GearboxLesson> = {}): GearboxLesson => ({
  measure: "TIME",
  clutches: ["E", "B"],
  way: "HOLD",
  gear: 7,
  downTo: null,
  ends: "GOES_ON",
  slowIn: null,
  speedFrom: null,
  speedTo: null,
  hint: "FEWER_REVS",
  ...more,
});
/** Two of its clutches have still to learn, and the car is on the road. */
const young = (more: Partial<GearboxSnapshot> = {}, of: Partial<GearboxLesson> = {}) =>
  gearboxCheck({
    state: "RUNNING",
    verdict: null,
    finding: "LEARNING",
    nearest: null,
    clutches: five(clutch("B", [9, 1], [35, 9]), clutch("E", [31, 2], [60, 4])),
    moment: { gear: "7", gearFits: true, revs: now(2740, 1000, 1800), oil: now(71, 50, 100), torque: now(96, 50, 120) },
    lesson: lesson(of),
    ...more,
  });
/** What the quarter says, in one line, without a car to ask. */
const told = (check: GearboxSnapshot | "failed" | null, isKept = false) => {
  const { big, text, now: moment, todo, foot } = orderOf(check, isKept);
  const steps = todo.map((one) => [one.title, one.text, ...one.steps].filter(Boolean).join(": "));
  return plain([big, text, moment && `[${moment.mark}] ${moment.title}: ${moment.text}`, ...steps, foot].filter(Boolean).join(" | "));
};

beforeEach(() => {
  window.localStorage.clear();
  act(() => setLanguage("uk"));
});

describe("what the gearbox has learned (ADR-0057)", () => {
  it.each([
    ["NO_CHECK", "Для цієї коробки такої перевірки немає", /лише для автоматичних коробок, і то не для всіх/],
    ["NOT_IN_DATA", "Перевірки коробки передач у даних ще немає", /старші за програму/],
    ["NO_ANSWER", "Блок коробки не відповідає", /Механічна коробка такого блока не має/],
  ] as const)("is closed where there is nothing to show, and says why: %s", async (offer, head, words) => {
    const car = await checked({ gearboxOffer: () => offer });
    expect(menu("gearbox")).toHaveClass("closed");
    fireEvent.click(menu("gearbox"));
    const window = within(screen.getByRole("dialog"));
    expect(window.getByRole("heading")).toHaveTextContent(head);
    expect(window.getByText(words)).toBeVisible();
    expect(car.asked).not.toContain("gearbox");
  });

  it("shows how far each clutch was corrected, whose block it is, and that the gearbox is in order", async () => {
    const car = await checked();
    fireEvent.click(menu("gearbox"));
    await waitFor(() => expect(rows()).toHaveLength(5));
    expect(rows()[4]).toBe("Фрикціон E | Час наповнення, мс: +61 навчено 12 разів | Тиск наповнення, мбар: +145 навчено 10 разів | у нормі");
    expect(rows()[1]).toContain("−4 навчено 11 разів");
    expect(tiles()).toEqual([
      "Передача | під час перевірки | P",
      "Оберти | під час перевірки | 712 об/хв",
      "Олива коробки | під час перевірки | 82 °C",
      "Момент | на вході в коробку | 18 Н·м",
    ]);
    expect(plain(document.querySelector(".gbfacts")?.textContent)).toBe("Блок коробки від цього автономер авто в ньому збігаєтьсяКодів несправностей у блоці коробки немає");
    expect(said()).toBe(
      "ПідсумокПовторитиКоробка в норміУсі 5 фрикціонів у межах норми. Найближче до межі фрикціон E: +61 мс, норма до +100.Коробка все одно смикає?Ці числа причини не показують. Подивіться коди інших блоків і покажіть коробку спеціалісту.НесправностіПідсумок збережено в історії сесій.",
    );
    // The block is asked whether it is this car's: it is told the car's own number.
    expect(car.requests.gearboxes.map((one) => one.vin)).toEqual([session.getState().named?.vin]);
    fireEvent.click(key("Несправності"));
    expect(heads()[0]).toBe("← Повернутися до коробки передач");
  });

  it("names the clutch that is past its limit, and opens the report a specialist needs, with every number in it", async () => {
    await checked({ gearbox: worn() });
    fireEvent.click(menu("gearbox"));
    await waitFor(() => expect(said()).toContain("Фрикціон E за межею"));
    expect(rows()[4]).toBe("Фрикціон E | Час наповнення, мс: +118 навчено 21 раз | Тиск наповнення, мбар: +310 навчено 17 разів | за межею");
    fireEvent.click(key("Звіт перевірки"));
    const report = screen.getByRole("dialog");
    expect(plain(report.textContent)).toContain("Коробка передач: за межею фрикціон E (+118 мс, норма до +100).");
    expect(plain([...report.querySelectorAll("tr")].at(-1)?.textContent)).toBe("E+118 мс · навчено 21 раз+310 мбар · навчено 17 разів");
    fireEvent.click(within(report).getByRole("button", { name: "Закрити" }));
    fireEvent.click(within(document.querySelector(".spdo") as HTMLElement).getByRole("button", { name: "Тести та сервіс" }));
    expect(title()).toBe("Тести та сервіс");
    expect(heads()[0]).toBe("← Повернутися до коробки передач");
  });

  it("leads the drive that teaches, says what to do now, and ends at the person's word", async () => {
    const car = await checked({ gearbox: young() });
    fireEvent.click(menu("gearbox"));
    await waitFor(() => expect(said()).toContain("Зменшіть оберти"));
    expect(tiles()).toEqual(["Передача | ✓як треба | 7", "Оберти | ✗до 1 800 | 2 740 об/хв", "Олива коробки | ✓прогріта | 71 °C", "Момент | ✓як треба | 96 Н·м"]);
    expect(rows().map((one) => one.split(" | ").at(-1))).toEqual(["у нормі", "ще вчиться", "у нормі", "у нормі", "ще вчиться"]);
    expect(rows()[1]).toContain("+9 навчено 1 з 3");
    expect(document.querySelector(".spbig")).toHaveClass("held");
    car.set({ gearbox: young({ moment: { gear: "7", gearFits: true, revs: now(1500, 1000, 1800), oil: now(71, 50, 100), torque: now(96, 50, 120) } }, { hint: "GOES_WELL" }) });
    await waitFor(() => expect(said()).toContain("Так тримати"));
    fireEvent.click(key("Зупинити"));
    await waitFor(() => expect(key("Повторити")).toBeEnabled());
    expect(said()).toContain("Фрикціони B і E ще вчаться");
    expect(said()).toContain("Щоб навчити, натисніть «Повторити» і їдьте вдвох.");
    expect(document.querySelector(".spnow")).toBeNull();
    expect(document.querySelector(".spbig")).not.toHaveClass("held");
    expect(tiles()[1]).toBe("Оберти | під час перевірки | 1 500 об/хв");
  });

  it("is told of in the session's history, this one's and an earlier one's", async () => {
    const earlier: KeptSession = {
      startedUnixMs: new Date(2026, 10, 14, 10).getTime(),
      car: null,
      answered: ["TCM"],
      silent: [],
      untold: [],
      behindGateway: [],
      notRead: [],
      codes: [],
      cleared: [],
      unansweredClears: [],
      checkMillivolts: 12_400,
      runningMillivolts: null,
      mileage: [],
      gateways: [],
      liveRead: false,
      stopStart: null,
      misfire: null,
      gearbox: { finding: "LEARNING", clutches: young().clutches, outside: [], wear: null },
      gears: null,
      fuelTrim: null,
      adblue: null,
      timingChain: null,
      crashRecords: null,
      alarmMemory: null,
      terrainModes: null,
      mayBeGateway: [],
      writtenBy: null,
    };
    await checked({ history: { kept: true, sessions: [earlier], unreadable: 0 } });
    fireEvent.click(menu("gearbox"));
    await waitFor(() => expect(said()).toContain("Коробка в нормі"));
    fireEvent.click(menu("sessions"));
    await waitFor(() => expect(document.querySelectorAll("tbody tr").length).toBeGreaterThan(1));
    const facts = () => Object.fromEntries([...document.querySelectorAll(".bfacts dt")].map((dt) => [dt.textContent, plain(dt.nextElementSibling?.textContent)]));
    const details = screen.getAllByRole("button", { name: /^Деталі/ });
    fireEvent.click(details[0]);
    expect(facts()).toMatchObject({ "Коробка передач": "фрикціони в нормі", "Що зроблено": expect.stringMatching(/коробка передач$/) });
    fireEvent.click(details[1]);
    expect(facts()["Коробка передач"]).toBe("ще вчаться фрикціони B і E");
  });

  it("is opened from the complaint SDD sends here with", async () => {
    await checked({
      complaints: () => ({ groups: [{ title: line("Коробка", "Gearbox", "Коробка"), complaints: [complaint("12", line("Смикає", "Jerks", "Дёргает"), [0])] }] }),
      causes: () => causes([advice("CHECK", "NEXT", { title: line("Навчені значення коробки", "What the gearbox has learned", "Обученные значения"), page: "GEARBOX" })]),
    });
    fireEvent.click(menu("cause"));
    fireEvent.click(await screen.findByLabelText("Смикає"));
    fireEvent.click(await screen.findByRole("button", { name: "Відкрити" }));
    expect(title()).toBe("Коробка передач");
  });
});

describe("what is said of the clutches", () => {
  it("says of a clutch past its limit how far, what that comes of, and what to do in what order", () => {
    expect(told(worn(), true)).toBe(
      "Фрикціон E за межею | Час наповнення +118 мс, норма до +100. Так буває від зносу або втрати тиску оливи. | Що робити: Збережіть звіт для спеціаліста.: Скиньте навчені значення й навчіть коробку знову.: Знову за межею? Покажіть коробку спеціалісту. | Підсумок збережено в історії сесій.",
    );
    // With codes in its block those come first.
    const held = orderOf(worn({ codes: 2 }), false).todo[0];
    expect([held.steps[0], held.page, held.hasReport]).toEqual(["Спершу розберіться з кодами в блоці коробки.", "faults", false]);
    // Of a pressure, and of a number under nought, nothing is said that is not known.
    const other = (value: number, limit: number) => told(worn({ outside: [{ clutch: "C", measure: "PRESSURE", value, limit }] })).split(" | ")[1];
    expect(other(-460, -400)).toBe("Тиск наповнення −460 мбар, норма до −400.");
    const several = worn({ outside: [{ clutch: "C", measure: "TIME", value: -33, limit: -30 }, { clutch: "A", measure: "TIME", value: 140, limit: 100 }] });
    expect(told(several)).toContain("Фрикціони A і C за межею | Найдалі фрикціон A: +140 мс, норма до +100. Так буває від зносу або втрати тиску оливи.");
  });

  it("does not take a gearbox for one in order where its block is another car's, tells not everything, or is silent", () => {
    expect(told(gearboxCheck({ finding: "ANOTHER_CAR", carNumber: "ANOTHER" }))).toContain("Блок коробки від іншого авто | У ньому записано номер іншого авто");
    expect(told(gearboxCheck({ finding: "NOT_TOLD" }), true)).toBe("Блок сказав не все | Про частину фрикціонів чисел немає, тож підсумку не буде. Повторіть перевірку.");
    expect(told(gearboxCheck({ verdict: "NO_ANSWER", finding: null }))).toBe("Блок коробки не відповідає | Перевірте кабель і запалювання, тоді повторіть.");
    expect(told(gearboxCheck({ verdict: "ENDED", finding: null }))).toBe("Перевірку зупинено | Натисніть «Повторити», щоб почати її знову.");
    expect(told(young({ state: "FINISHED", verdict: "NO_ANSWER", lesson: null }))).toContain("Фрикціони B і E ще вчаться");
    expect(told(young({ state: "FINISHED", verdict: "NO_ANSWER", lesson: null }))).toContain("Блок коробки перестав відповідати: це останні числа.");
    expect(told("failed")).toContain("Перевірка не почалася");
    expect(told(null)).toBe("Зчитую, чого навчився кожен фрикціон.");
    const unread = five().map((one) => ({ ...one, time: { mark: "WAITING" as const, value: null, learned: null } }));
    expect(told(young({ finding: null, lesson: null, clutches: unread }))).toBe("Зчитую, чого навчився кожен фрикціон.");
    // The last of them has just learned: every number is read again before the word on it.
    expect(told(young({ finding: null, lesson: null }))).toBe("Навчено. Зчитую числа ще раз.");
    expect([null, { finding: "NOT_TOLD" as const, clutches: five(), outside: [], wear: null }].map(endOfGearbox)).toEqual([null, null]);
  });

  it("judges a nine-speed gearbox by the time alone, shows its pressure without a norm, and asks for the lever once it has learned", () => {
    const four = [clutch("B", [9, 3], [-40, 1], false), clutch("C", [14, 4], [25, 4], false), clutch("D", [22, 5], [-30, 6], false), clutch("E", [31, 4], [60, 3], false)];
    const check = gearboxCheck({ clutches: four, pressure: { unit: "mbar", from: -450, to: 700, min: null, max: null }, nearest: null, leverAfter: true });
    expect(told(check)).toBe(
      "Коробка в нормі | Час наповнення всіх 4 фрикціонів у межах норми. | Насамкінець: На місці, з натиснутим гальмом, поводіть важелем: N–D–N і N–R–N, по п’ять разів. | Коробка все одно смикає?: Ці числа причини не показують. Подивіться коди інших блоків і покажіть коробку спеціалісту.",
    );
    expect(axisOf("PRESSURE", check.pressure)).toMatchObject({ hasLimits: false, ticks: [[0, "−450"], [expect.closeTo(39.13, 1), "0"], [100, "+700"]] });
    expect(axisOf("TIME", check.time)).toMatchObject({ hasLimits: true, zone: [10, 75], ticks: [[10, "−30"], [25, "0"], [75, "+100"]] });
    // Fewer than three times is not «not yet» where nothing is waited for.
    expect(rowsOf(check)[0]).toMatchObject({ mark: "GOOD", cells: [{ note: "навчено 3\u00a0рази" }, { note: "навчено 1\u00a0раз", tone: "" }] });
  });

  it("says what the driver does at this very moment", () => {
    const at = (hint: GearboxHint, more: Partial<GearboxLesson> = {}) => {
      const moment = { gear: "3", gearFits: null, revs: now(900, 1000, 1800), oil: now(42, 50, 100), torque: now(20, 50, 120) };
      return told(young({ moment }, { hint, ...more })).split(" | ")[2];
    };
    expect(at("START_THE_ENGINE")).toBe("[NEXT] Заведіть двигун: коробка вчиться лише на ходу");
    expect(at("WARM_THE_OIL")).toBe("[BAD] Прогрійте коробку: треба від 50 до 100 °C");
    expect(at("LET_IT_COOL")).toBe("[BAD] Хай охолоне: треба від 50 до 100 °C");
    expect(at("MOVE_THE_LEVER")).toBe("[NEXT] Поводіть важелем: гальмо натиснуте: N–D–N і N–R–N, по п’ять разів");
    // The lever's way there and back stays on one line.
    const lever = young({}, { hint: "MOVE_THE_LEVER" });
    expect(orderOf(lever, false).now?.text).toContain("N\u2060–\u2060D\u2060–\u2060N");
    expect(at("TAKE_THE_GEAR")).toBe("[NEXT] Увімкніть сьому: і тримайте її");
    expect(at("LEAVE_THE_GEAR", { gear: 3 })).toBe("[NEXT] Тепер четверту: тоді знову третю");
    expect(at("TRY_ANOTHER", { gear: 8, slowIn: 4 })).toBe("[NEXT] Спробуйте восьму: навчання затягнулося");
    expect(at("TRY_ANOTHER")).toBe("[NEXT] Змініть передачу: і поверніться на сьому");
    expect(at("GO_UP")).toBe("[NEXT] Розганяйтеся: плавно, доки не ввімкне сьому");
    expect(at("LET_IT_ROLL", { downTo: 5 })).toBe("[NEXT] Відпустіть газ: без гальма, доки не ввімкне п’яту");
    expect(at("START_AGAIN")).toBe("[NEXT] Зупиніться: і почніть знову");
    expect(at("MORE_REVS")).toBe("[BAD] Додайте обертів: треба від 1 000 до 1 800");
    expect(at("FEWER_REVS")).toBe("[BAD] Зменшіть оберти: треба від 1 000 до 1 800");
    expect(at("MORE_GAS")).toBe("[BAD] Додайте газу: треба від 50 до 120 Н·м");
    expect(at("LESS_GAS")).toBe("[BAD] Менше газу: треба від 50 до 120 Н·м");
    expect(at("GOES_WELL")).toBe("[GOOD] Так тримати: коробка вчиться");
  });

  it("tells of each way of teaching before the person sets off", () => {
    // Those it teaches are all that have still to learn.
    const drive = (of: Partial<GearboxLesson>) => {
      const clutches = five(...(of.clutches ?? ["B", "E"]).map((name) => clutch(name, [9, 1], [35, 1])));
      return plain(orderOf(young({ clutches }, of), false).todo.map((one) => [one.title, ...one.steps.slice(1)].join(" | ")).join());
    };
    expect(drive({})).toBe("Навчіть їх у дорозі | Увімкніть режим S і тримайте сьому передачу. | Їдьте рівно, з легким газом, доки не навчаться.");
    expect(drive({ clutches: ["D"], gear: 6, speedFrom: 80, speedTo: 100 })).toBe(
      "Навчіть його в дорозі | Увімкніть режим S і тримайте шосту передачу. | Їдьте рівно, 80–100 км/год, доки не навчиться.",
    );
    expect(drive({ clutches: ["E"], way: "HOLD_AND_LEAVE", gear: 3 })).toBe(
      "Навчіть його в дорозі | Увімкніть режим S і третю передачу. | Щойно навчиться ще раз, увімкніть четверту і поверніться.",
    );
    const shifts = { measure: "PRESSURE", way: "UP_AND_DOWN" } as const;
    expect(drive({ ...shifts, clutches: ["E", "B"], downTo: 5 })).toBe(
      "Навчіть їх у дорозі | У режимі D плавно розженіться, доки коробка не ввімкне сьому. | Відпустіть газ і котіться без гальма, доки не ввімкне п’яту. І так знову.",
    );
    expect(drive({ ...shifts, clutches: ["E"], gear: 2, ends: "AT_REST" })).toContain("доки коробка не ввімкне другу. | Зупиніться й почніть знову.");
    // A shift from a lower gear than it rolls to teaches as well: the round begins from rest.
    expect(drive({ ...shifts, clutches: ["E", "B"], downTo: 5, ends: "AT_REST" })).toMatch(/Відпустіть газ і котіться, доки не ввімкне п’яту\. \| Зупиніться й почніть знову\.$/);
    expect(told(young({ clutches: five().map((one) => clutch(one.name, [9, 1], [35, 9])) }, { clutches: ["E", "B"] }))).toMatch(
      /^Усі фрикціони ще вчаться .*Спершу навчіть B і E: /,
    );
  });

  it("says what is not known as not known", () => {
    const waits = gearboxCheck({ state: "RUNNING", verdict: null, finding: null, carNumber: "WAITING", codes: null, moment: { gear: null, gearFits: null, revs: now(null), oil: now(null), torque: now(null) } });
    expect(tilesOf(waits).map((one) => `${one.words} ${one.figure}`)).toEqual(Array(4).fill("зчитую… —"));
    expect(factsOf(waits).map((one) => `${one.words}: ${one.note}`)).toEqual(["Номер авто в блоці коробки: зчитую…", "Коди в блоці коробки: зчитую…"]);
    const notes = (["UNTOLD", "NOT_COMPARED"] as const).map((carNumber) => factsOf(gearboxCheck({ carNumber }))[0].note);
    expect(notes).toEqual(["цей блок його не каже", "порівняти не вдалося"]);
    expect(factsOf(gearboxCheck({ carNumber: "NOT_COMPARED", codes: 2 })).map((one) => `${one.mark} ${one.words}`)).toEqual(["WAITING Номер авто в блоці коробки", "BAD Кодів у блоці коробки: 2"]);
  });

  it("has a cross on the one number the box speaks of, and on no other", () => {
    const moment = { gear: "P", gearFits: false, revs: now(700, 1000, 1800), oil: now(120, 50, 100), torque: now(10, 50, 120) };
    const words = (hint: GearboxHint) => tilesOf(young({ moment }, { hint })).map((one) => plain(`${one.mark === "BAD" ? "✗" : ""}${one.words}`));
    expect(words("LET_IT_COOL")).toEqual(["зараз", "двигун працює", "✗до 100", "на вході в коробку"]);
    expect(words("MOVE_THE_LEVER")).toEqual(["зараз", "двигун працює", "зараз", "на вході в коробку"]);
    expect(words("TAKE_THE_GEAR")).toEqual(["✗потрібна 7", "двигун працює", "зараз", "на вході в коробку"]);
    expect(words("MORE_REVS")).toEqual(["зараз", "✗від 1 000", "зараз", "на вході в коробку"]);
    expect(words("MORE_GAS")).toEqual(["зараз", "двигун працює", "зараз", "✗від 50"]);
  });

  it("puts into one line, for the history and the report, what is past its limits and by how much", () => {
    const line = (...outside: Array<readonly [clutch: string, measure: "TIME" | "PRESSURE", value: number, limit: number]>) =>
      plain(endOfGearbox({ finding: "OUTSIDE", clutches: five(), outside: outside.map(([name, measure, value, limit]) => ({ clutch: name, measure, value, limit })), wear: null }));
    expect(line(["E", "TIME", 118, 100], ["E", "PRESSURE", 460, 400])).toBe("за межею фрикціон E (+118 мс, норма до +100; +460 мбар, норма до +400)");
    expect(line(["A", "TIME", 140, 100], ["C", "PRESSURE", -430, -400])).toBe("за межею фрикціони A (+140 мс, норма до +100) і C (−430 мбар, норма до −400)");
    expect(plain(endOfGearbox({ finding: "LEARNING", clutches: five(clutch("D", [7, 1], [20, 8])), outside: [], wear: null }))).toBe("ще вчиться фрикціон D");
  });

  it("is said in one language at a time", () => {
    act(() => setLanguage("en"));
    expect(told(worn())).toContain("Clutch E is past its limit | The filling time is +118 ms, up to +100 is allowed. Wear or lost oil pressure does that.");
    expect(told(gearboxCheck())).toContain("All 5 clutches are within their limits. Clutch E is the nearest to its limit: +61 ms, up to +100 is allowed.");
    act(() => setLanguage("ru"));
    expect(told(young())).toContain("Фрикционы B и E ещё учатся | Верить числам рано: каждый должен обучиться хотя бы 3 раза. | [BAD] Снизьте обороты: нужно от 1 000 до 1 800");
    expect(told(young())).toContain("Включите режим S и держите седьмую передачу.");
  });
});

/** The older six-speed gearbox on the same page («Так, будуємо», 2026-12-29): one clutch is judged, by its pressure alone. */
describe("the wear of an older gearbox (ADR-0057)", () => {
  const WORN_ONE = [[40, 96], [85, 164], [-60, 231], [30, 88], [520, 187]] as const;
  const YOUNG_ONES = [[-20, 1], [45, 4], [-70, 5], [15, 1], [60, 2]] as const;
  /** On the road, in this gear. */
  const driven = (hint: GearboxHint, gear: string, of: Partial<GearboxLesson> = {}) =>
    wearCheck(YOUNG_ONES, {
      state: "RUNNING",
      verdict: null,
      moment: { gear, gearFits: null, revs: now(1980), oil: now(74, 50, 100), torque: now(124, 102, 150) },
      lesson: lesson({ measure: "PRESSURE", clutches: ["E", "A", "D"], way: "UP_AND_DOWN", gear: 5, downTo: 4, ends: "BRAKE_HELD", hint, ...of }),
    });

  it("shows one scale, the norm of the one clutch that has it, and when each takes hold", async () => {
    await checked({ gearbox: wearCheck() });
    fireEvent.click(menu("gearbox"));
    await waitFor(() => expect(rows()).toHaveLength(5));
    expect([...document.querySelectorAll(".gbhead b")].map((one) => one.textContent)).toEqual(["Тиск наповнення, мбар", "Коли вмикається"]);
    expect([...document.querySelectorAll(".gbticks i")].map((one) => one.textContent)).toEqual(["0", "+450"]);
    expect(document.querySelector(".gbhead small")?.textContent).toBe("норма лише для E");
    expect([...document.querySelectorAll(".gbwhen")].map((one) => one.textContent)).toEqual(["5 → 4", "2 → 3", "1 → 2", "перед зупинкою", "3 → 4"]);
    expect([...document.querySelectorAll(".gbrows > li")].map((one) => one.querySelectorAll(".zone").length)).toEqual([0, 0, 0, 0, 1]);
    // Of the clutches nobody judges nothing is said.
    expect(rows()[3]).toBe("Фрикціон D | Тиск наповнення, мбар: +25 навчено 97 разів | ");
    expect(rows()[4]).toBe("Фрикціон E | Тиск наповнення, мбар: +145 навчено 176 разів | у нормі");
    expect(tiles()[1]).toBe("Оберти | під час перевірки | 0 об/хв");
    expect(plain(document.querySelector(".gbfacts")?.textContent)).toBe("Номер авто в блоці коробкицей блок його не кажеКодів несправностей у блоці коробки немає");
    expect(said()).toContain(
      "Коробка в норміФрикціон E: +145 мбар, норма до +450. Ознак зносу немає.Чому саме фрикціон EОлива до нього йде через втулку, яка в таких коробках зношується. Тиск падає, і блок додає його дедалі більше.Коробка все одно смикає?",
    );
  });

  it("says what a pressure past the limit comes of and what not to do, and gives the specialist the numbers", async () => {
    await checked({ gearbox: wearCheck(WORN_ONE, { codes: 2, wearCodes: ["P0734", "P2704"] }) });
    fireEvent.click(menu("gearbox"));
    await waitFor(() => expect(said()).toContain("Фрикціон E за межею"));
    expect(said()).toContain("Тиск наповнення +520 мбар, норма до +450. Так буває, коли зносилася втулка, через яку до нього йде олива.");
    expect(said()).toContain("Навчених значень не скидайте: число зникне, а знос лишиться.");
    expect(plain(document.querySelector(".gbfacts")?.textContent)).toContain("Кодів у блоці коробки: 2P0734 і P2704 бувають від цього ж зносу");
    expect([...document.querySelectorAll(".spkeys button")].map((one) => one.textContent)).toEqual(["Звіт перевірки", "Несправності"]);
    fireEvent.click(key("Звіт перевірки"));
    const report = screen.getByRole("dialog");
    expect(plain(report.textContent)).toContain("Коробка передач: за межею фрикціон E (+520 мбар, норма до +450).");
    const table = [...report.querySelectorAll("table")].at(-1);
    expect([...(table?.querySelectorAll("tr") ?? [])].map((one) => plain([...one.children].map((cell) => cell.textContent).join(" | "))).filter((_, at) => at === 0 || at === 5)).toEqual([
      "Фрикціон | Тиск наповнення",
      "E | +520 мбар · навчено 187 разів",
    ]);
  });

  it("leads the driver from gear to gear, down with the pedal let go, and to a stop with the brake held", () => {
    const at = (hint: GearboxHint, gear: string, of: Partial<GearboxLesson> = {}) => {
      const check = driven(hint, gear, of);
      const { mark, words } = tilesOf(check)[0];
      return `${told(check).split(" | ")[2]} | ${mark === "BAD" ? "✗" : ""}${words}`;
    };
    expect(at("GO_UP", "3")).toBe("[NEXT] Розганяйтеся: плавно, доки не ввімкне четверту | ✗потрібна 4");
    expect(at("GO_UP", "P")).toBe("[NEXT] Розганяйтеся: плавно, доки не ввімкне п’яту | зараз");
    expect(at("LET_IT_ROLL", "5")).toBe("[NEXT] Відпустіть газ: без гальма, доки не ввімкне четверту | ✗потрібна 4");
    expect(at("BRAKE", "3")).toBe("[NEXT] Гальмуйте: до зупинки й тримайте гальмо 10 секунд | зараз");
    expect(at("LESS_GAS", "3")).toBe("[BAD] Менше газу: треба від 102 до 150 Н·м | зараз");
    const steps = (of: Partial<GearboxLesson> = {}) => orderOf(driven("GO_UP", "3", of), false).todo[0].steps.slice(2);
    expect(steps()).toEqual(["Відпустіть газ і котіться, доки не ввімкне четверту.", "Загальмуйте до зупинки й тримайте гальмо 10 секунд. І так знову."]);
    expect(steps({ downTo: null })).toEqual(["Загальмуйте до зупинки й тримайте гальмо 10 секунд. І так знову."]);
    expect(told(driven("GO_UP", "3"))).toMatch(/^Фрикціони A, D і E ще вчаться \| .* \| Навчіть їх у дорозі: /);
    // Those that have learned are told from those that have not, though nobody judges them.
    expect(rowsOf(driven("GO_UP", "3")).map((one) => one.mark)).toEqual(["LEARNING", "LEARNED", "LEARNED", "LEARNING", "LEARNING"]);
  });

  it("does not send onto the road where there is no drive for the gearbox, and says why a block may tell nothing", () => {
    expect(told(wearCheck(YOUNG_ONES))).toMatch(/Коробка вчиться сама, у звичайній їзді\. Поїздіть і повторіть перевірку\.$/);
    expect(told(wearCheck(YOUNG_ONES, { verdict: "ENDED" }))).toMatch(/Щоб навчити, натисніть «Повторити» і їдьте вдвох\.$/);
    expect(told(wearCheck(undefined, { finding: "NOT_TOLD" }))).toBe(
      "Блок сказав не все | Без чисел про фрикціон E підсумку не буде. Так буває, коли програма в блоці стара: її оновлюють на сервісі.",
    );
  });

  it("is told of in the history and in the report by the pressure alone", () => {
    const kept = (check: GearboxSnapshot) => keptGearbox(check, null);
    expect(endOfGearbox(kept(wearCheck()))).toBe("ознак зносу немає");
    expect(endOfGearbox(kept(wearCheck(YOUNG_ONES)))).toBe("ще вчаться фрикціони A, D і E");
    expect(figuresOf(kept(wearCheck())).head).toEqual(["Фрикціон", "Тиск наповнення"]);
    expect(figuresOf(kept(gearboxCheck())).head).toEqual(["Фрикціон", "Час наповнення", "Тиск наповнення"]);
    act(() => setLanguage("en"));
    expect(told(wearCheck(WORN_ONE))).toContain("Clutch E is past its limit | The filling pressure is +520 mbar, up to +450 is allowed. It happens when the bush its oil comes through is worn.");
    expect(told(wearCheck())).toContain("Clutch E: +145 mbar, up to +450 is allowed. There are no signs of wear.");
  });
});
