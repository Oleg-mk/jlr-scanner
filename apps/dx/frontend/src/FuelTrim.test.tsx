import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";
import { App } from "./App";
import type { FuelTrimHint, FuelTrimLead, FuelTrimOff, FuelTrimSnapshot, KeptFuelTrim, KeptSession } from "./contracts.generated";
import { barsOf, cellOf, endOfFuelTrim, factsOf, fieldsOf, legendOf, orderOf, tableOf, tilesOf } from "./fuelTrimView";
import { PAGES, type PageId } from "./pages";
import { CarSession, type Pace } from "./session";
import { advice, causes, code, complaint, fake, learned, line, memory, mixture, now, read, rowsOfCylinders, type Fake } from "./test/fake";
import { setLanguage } from "./words";

/** «Паливна суміш» (ADR-0058; the owner's «Так, будуємо» of 2026-12-29): how much fuel the engine adds, or takes away. */
const QUICK: Pace = { watch: 5, follow: 1, askAgain: 5, askFor: 20, volts: 5, restart: 1 };
let session: CarSession;
const checked = async (more: Parameters<typeof fake>[0] = {}): Promise<Fake> => {
  const car = fake({ cable: "ADAPTER_DETECTED", answers: { PCM: read("PCM", { dtcs: [] }) }, ...more });
  session = new CarSession(car.core, QUICK);
  render(<App session={session} />);
  await screen.findByText(/прочитано \d+/);
  return car;
};
const holding = (...names: string[]) => ({ answers: { PCM: read("PCM", { dtcs: names.map((name) => code(name)) }) } });
const key = (name: string | RegExp) => screen.getByRole("button", { name });
const menu = (id: PageId) => [...document.querySelectorAll<HTMLElement>(".nav button")][PAGES.findIndex((page) => page.id === id)];
const title = () => document.querySelector(".head h2")?.textContent;
/** The engine's checks are views of one page (2027-01-02): the name of the open one, and the key of each. */
const view = () => document.querySelector(".split .panelhead h3")?.textContent;
const tab = (name: RegExp) => within(screen.getByRole("group", { name: "Перевірки двигуна" })).getByRole("button", { name });
const open = () => {
  fireEvent.click(menu("engine"));
  fireEvent.click(tab(/^Суміш/));
};
const plain = (text: string | null | undefined) => (text ?? "").replaceAll("\u00a0", " ").replaceAll("\u2060", "");
const said = () => plain(document.querySelector(".spdo")?.textContent);
const heads = () => [...document.querySelectorAll(".headbtns button")].map((one) => one.textContent);
const tiles = () => [...document.querySelectorAll(".stats > .stat")].map((one) => plain(["div", "small", "strong"].map((part) => one.querySelector(part)?.textContent).join(" | ")));
const lines = (of: string) => [...document.querySelectorAll(of)].map((one) => [...one.children].map((each) => plain(each.textContent)).join(" | "));

/** The memory of an engine whose second row is short of fuel, the more the greater the load. */
const OFF: FuelTrimOff = { mark: "BAD", rows: [2], place: "LOAD", isGoodElsewhere: true, value: 17.4, limit: 8.5, isOfNow: false };
const starved = (more: Partial<FuelTrimSnapshot> = {}) =>
  memory({
    finding: "LEAN",
    rows: rowsOfCylinders([1.6, 0.8, 1.2, 2.0, 2.7].map((one) => learned(one)), [2.3, 3.1, 7.4, 12.5, 17.4].map((one) => learned(one))),
    off: OFF,
    apart: { mark: "BAD", value: 14.7, usual: 3, row: 2 },
    causes: ["Засмічений паливний фільтр", "Несправний витратомір повітря", "Слабкий насос", "Стара форсунка"].map((one) => line(one, one, one)),
    ...more,
  });
/** An engine of one row that sucks in air: too lean at idle alone. */
const LEAK: FuelTrimOff = { mark: "BAD", rows: [1], place: "IDLE", isGoodElsewhere: true, value: 13.3, limit: 9, isOfNow: false };
const leaking = (more: Partial<FuelTrimSnapshot> = {}) => mixture({ finding: "LEAN", rows: rowsOfCylinders([learned(13.3, 2.3), learned(3.1, -0.8)]), off: LEAK, apart: null, ...more });
/** Four loads by four speeds, as the older engines keep it: the two rows lean where both are small. */
const FIELDS: FuelTrimSnapshot["speeds"] = [{ from: 615, to: 900 }, { from: 900, to: 1800 }, { from: 1800, to: 3000 }, { from: 3000, to: null }];
const field = (...values: Array<number | null>) => values.map((one) => learned(one, null, one === null ? "NOT_LEARNED" : undefined));
const older = (more: Partial<FuelTrimSnapshot> = {}) =>
  memory({
    finding: "LEAN",
    loads: 4,
    speeds: FIELDS,
    rows: rowsOfCylinders(
      [...field(18.6, 11.2, 4.1, 2.2), ...field(9.4, 5.2, 2.3, 1.6), ...field(2.9, 1.7, 1.1, 1.4), ...field(null, 1.2, 0.8, 1.9)],
      [...field(19.3, 12.0, 4.7, 2.5), ...field(10.1, 5.9, 2.6, 1.8), ...field(3.4, 2.0, 0.9, 1.2), ...field(null, 1.8, 0.4, 2.1)],
    ),
    off: { mark: "BAD", rows: [1, 2], place: "IDLE", isGoodElsewhere: true, value: 19.3, limit: 8.5, isOfNow: false },
    apart: { mark: "GOOD", value: 0.8, usual: 3, row: null },
    ...more,
  });
const lead = (hint: FuelTrimHint, more: Partial<FuelTrimLead> = {}): FuelTrimLead => ({ hint, atSpeed: false, secondsLeft: 0, ...more });
/** While it is measured: idle is done, and the engine is held at speed. */
const measuring = (more: Partial<FuelTrimSnapshot> = {}) =>
  mixture({
    state: "RUNNING",
    verdict: null,
    finding: null,
    rows: rowsOfCylinders([learned(3.1, 0.8), learned(null)], [learned(4.7, 1.6), learned(null)]),
    moment: { revs: now(2040, 1750, 2250), coolant: now(91, 75), fuel: now(46, 5), inHand: true },
    lead: lead("HOLD", { atSpeed: true, secondsLeft: 20 }),
    ...more,
  });

/** What the history keeps of a check that came to its end. */
const kept = ({ finding, verdict, loads, speeds, rows, off, apart, after }: FuelTrimSnapshot): KeptFuelTrim => ({
  finding: finding!,
  verdict: verdict!,
  loads,
  speeds,
  rows,
  off,
  apart,
  after,
});

/** What the quarter says, in one line, without a car to ask. */
const told = (check: FuelTrimSnapshot | "failed" | null, held: string[] | null = [], isKept = false) => {
  const { big, text, now: moment, todo, foot } = orderOf(check, { held, isKept, hasMisfire: true });
  const steps = todo.map((one) => [one.title, one.text, one.causes?.join("; "), one.rest?.words, ...one.steps].filter(Boolean).join(": "));
  return plain([big, text, moment && `[${moment.mark}] ${moment.title}: ${moment.text}`, ...steps, foot].filter(Boolean).join(" | "));
};

beforeEach(() => {
  window.localStorage.clear();
  act(() => setLanguage("uk"));
});

describe("the mixture the engine burns (ADR-0058)", () => {
  it.each([
    ["NO_CHECK", "Для цього двигуна такої перевірки немає", /показують лише бензинові двигуни/],
    ["NOT_IN_DATA", "Перевірки паливної суміші в даних ще немає", /старші за програму/],
  ] as const)("is closed where there is nothing to show, and says why: %s", async (offer, head, words) => {
    const car = await checked({ fuelTrimOffer: () => offer });
    open();
    expect(view()).toBe("Пропуски запалювання");
    expect(tab(/^Суміш/)).toHaveAccessibleName(/ще закрита$/);
    const window = within(screen.getByRole("dialog"));
    expect(window.getByRole("heading")).toHaveTextContent(head);
    expect(window.getByText(words)).toBeVisible();
    expect(car.asked).not.toContain("mixture");
  });

  it("leads the person through the two measurements, and says that the mixture is in order", async () => {
    const car = await checked({ fuelTrim: measuring() });
    open();
    await waitFor(() => expect(said()).toContain("Холостий хід виміряно"));
    expect(tiles()).toEqual([
      "Оберти | ✓треба 2 000 | 2 040 об/хв",
      "Двигун | охолодна рідина | 91 °C",
      "Паливо в баку | треба понад 5 % | 46 %",
      "Суміш | за датчиками кисню | регулюється",
    ]);
    expect(said()).toBe(
      "ПідсумокЗупинитиХолостий хід виміряноОбидва ряди в межах норми. Лишився вимір на обертах.Тримайте 2 000 обертівще 20 секунд, важіль у P або NНавіщо два виміриЗайве повітря видно на холостому ходу, а брак палива — на обертах.",
    );
    expect(lines(".fthead")).toEqual(["Режим | Холостий хідвиміряно | 2 000 об/хввимірюю"]);
    car.set({ fuelTrim: mixture() });
    await waitFor(() => expect(said()).toContain("Суміш у нормі"));
    expect(said()).toContain("Обидва ряди в межах і на холостому ходу, і на обертах. Найдалі від нуля ряд 2: +4,7 %, норма до +9.");
    expect(lines(".ftnums")).toEqual([
      "Ряд циліндрів | 12 | 12",
      "Навчене, % | Ряд 1, Холостий хід: +3,1Ряд 2, Холостий хід: +4,7 | Ряд 1, 2 000 об/хв: +2,3Ряд 2, 2 000 об/хв: +3,9",
      "Зараз, % | Ряд 1, Холостий хід: +0,8Ряд 2, Холостий хід: +1,6 | Ряд 1, 2 000 об/хв: −0,8Ряд 2, 2 000 об/хв: +0,4",
    ]);
    expect(plain(document.querySelector(".gbfacts")?.textContent)).toBe("Кодів про суміш немаєу блоці двигунаРізниця між рядами 1,6 %норма до 3");
    // Not all is told by these numbers: the two pages that go on from here lead back.
    fireEvent.click(within(document.querySelector(".spdo") as HTMLElement).getByRole("button", { name: "Пропуски запалювання" }));
    expect([title(), view()]).toEqual(["Двигун", "Пропуски запалювання"]);
    expect(heads()[0]).toBe("← Повернутися до паливної суміші");
    fireEvent.click(key("← Повернутися до паливної суміші"));
    expect([title(), view()]).toEqual(["Двигун", "Паливна суміш"]);
  });

  it("leads to no page that this engine has closed for good", async () => {
    await checked({ misfireOffer: () => "NO_CHECK", fuelTrim: memory() });
    open();
    await waitFor(() => expect(said()).toContain("Суміш у нормі"));
    expect(said()).toContain("Подивіться коди.");
    const keys = [...document.querySelectorAll(".spdo .sptodo button")].map((one) => one.textContent);
    expect(keys).toEqual(["Несправності"]);
  });

  it("names the row that is short of fuel, sends to the code with every cause, and puts every number into the report", async () => {
    await checked({ fuelTrim: starved(), ...holding("P0174-00") });
    open();
    await waitFor(() => expect(said()).toContain("Ряд 2: бідна суміш"));
    expect(tiles()).toEqual([
      "Оберти | двигун стоїть | 0 об/хв",
      "Двигун | охолодна рідина | 24 °C",
      "Навчено | ділянок у кожному ряду | 5 з 5",
      "Після каталізатора | норма до 1 % | +0,2 %",
    ]);
    expect(said()).toBe(
      "ПідсумокПовторитиРяд 2: бідна сумішЩо більше навантаження, то більше палива додає двигун: до +17,4 %, норма до +8,5. Ряд 1 у нормі." +
        "Можливі причиниЗасмічений паливний фільтрНесправний витратомір повітряще 2 — у «Несправностях»" +
        "Що робитиЗбережіть звіт.Усуньте причину.Поїздіть під навантаженням і перевірте ще раз.Звіт перевіркиПідсумок збережено в історії сесій.",
    );
    expect(plain(document.querySelector(".gbfacts")?.textContent)).toBe("Код P0174 у блоці двигунаряд 2: суміш надто біднаРізниця між рядами 14,7 %норма до 3: шукайте в ряду 2");
    expect(lines(".fthead")).toEqual(["Навантаження | найменше | мале | середнє | велике | найбільше"]);
    fireEvent.click(key("Звіт перевірки"));
    const report = screen.getByRole("dialog");
    expect(plain(report.textContent)).toContain("Паливна суміш: ряд 2: бідна, +17,4 %, норма до +8,5.");
    expect(plain([...report.querySelectorAll("tr")].at(-1)?.textContent)).toBe("Ряд 2+2,3 %+3,1 %+7,4 %+12,5 %+17,4 %");
    fireEvent.click(within(report).getByRole("button", { name: "Закрити" }));
    fireEvent.click(key("ще 2 — у «Несправностях»"));
    expect(title()).toBe("Коди несправностей");
    expect(heads()[0]).toBe("← Повернутися до паливної суміші");
  });

  it("shows by the load and the speed what the older engines keep so, a table for each row of cylinders", async () => {
    await checked({ fuelTrim: older(), ...holding("P0171-00", "P0174-00") });
    open();
    await waitFor(() => expect(said()).toContain("Схоже на підсмокт повітря"));
    expect(said()).toContain("Обидва ряди бідні лише за малого навантаження і низьких обертів: двигун додає до +19,3 % палива, норма до +8,5. Під навантаженням усе гаразд.");
    expect(tiles()[2]).toBe("Навчено | ділянок в обох рядах | 30 з 32");
    expect(plain(document.querySelector(".gbfacts")?.textContent)).toContain("Коди P0171 і P0174 у блоці двигунаобидва ряди: суміш надто бідна");
    // The greatest load stands first, as SDD has it, and what is not learned says so.
    const table = within(screen.getByRole("table"));
    expect(table.getAllByRole("row").map((one) => plain(one.textContent))).toEqual([
      "НавантаженняРяд 1Ряд 2",
      "найбільше—не навчено+1,2+0,8+1,9—не навчено+1,8+0,4+2,1",
      "велике+2,9+1,7+1,1+1,4+3,4+2,0+0,9+1,2",
      "середнє+9,4бідна+5,2+2,3+1,6+10,1бідна+5,9+2,6+1,8",
      "мале+18,6бідна+11,2бідна+4,1+2,2+19,3бідна+12,0бідна+4,7+2,5",
      "Оберти, об/хв615–900900–1 8001 800–3 000понад 3 000615–900900–1 8001 800–3 000понад 3 000",
    ]);
    const marks = (of: string) => [...document.querySelectorAll(`${of} .spmark`)].map((one) => ["bad", "warn", "good"].find((kind) => one.classList.contains(kind)));
    expect(marks(".fgcell")).toEqual(["warn", "warn", "bad", "warn", "bad", "warn"]);
    expect(marks(".ftlegend")).toEqual(["warn", "bad"]);
    expect(plain(document.querySelector(".ftlegend")?.textContent)).toBe("норма до 8,5увага до 15понад 15");
  });

  it("is told of in the session's history, this one's and an earlier one's", async () => {
    const earlier: KeptSession = {
      startedUnixMs: new Date(2026, 10, 14, 10).getTime(),
      car: null,
      answered: ["PCM"],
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
      gearbox: null,
      gears: null,
      fuelTrim: kept(leaking()),
      adblue: null,
      timingChain: null,
      crashRecords: null,
      alarmMemory: null,
      terrainModes: null,
      mayBeGateway: [],
      writtenBy: null,
    };
    await checked({ history: { kept: true, sessions: [earlier], unreadable: 0 } });
    open();
    await waitFor(() => expect(said()).toContain("Суміш у нормі"));
    fireEvent.click(menu("sessions"));
    await waitFor(() => expect(document.querySelectorAll("tbody tr").length).toBeGreaterThan(1));
    const facts = () => Object.fromEntries([...document.querySelectorAll(".bfacts dt")].map((dt) => [dt.textContent, plain(dt.nextElementSibling?.textContent)]));
    const details = screen.getAllByRole("button", { name: /^Деталі/ });
    fireEvent.click(details[0]);
    expect(facts()).toMatchObject({ "Паливна суміш": "у нормі", "Що зроблено": expect.stringMatching(/паливна суміш$/) });
    fireEvent.click(details[1]);
    expect(facts()["Паливна суміш"]).toBe("бідна, +13,3 %, норма до +9");
  });

  it("is opened from the complaint SDD sends here with", async () => {
    await checked({
      ...holding("P0171-00"),
      complaints: () => ({ groups: [{ title: line("Двигун", "Engine", "Двигатель"), complaints: [complaint("12", line("Тягне погано", "Pulls badly", "Тянет плохо"), [0])] }] }),
      causes: () => causes([advice("CHECK", "NEXT", { title: line("Поправки палива", "Fuel corrections", "Поправки топлива"), page: "FUEL_TRIM" })]),
    });
    fireEvent.click(menu("cause"));
    fireEvent.click(await screen.findByLabelText("Тягне погано"));
    fireEvent.click(await screen.findByRole("button", { name: "Відкрити" }));
    expect(view()).toBe("Паливна суміш");
  });
});

describe("what is said of the mixture", () => {
  it("says where it is off, by how much, what may be behind it, and what to do", () => {
    // Of one row of cylinders there is nothing to say which it is; with no code of it all the causes stand here.
    const three = ["Тріснутий шланг", "Клапан вентиляції картера", "Прокладка колектора"].map((one) => line(one, one, one));
    expect(told(leaking({ causes: three }), [], true)).toBe(
      "Схоже на підсмокт повітря | На холостому ходу двигун додає +13,3 % палива, норма до +9, а на обертах усе гаразд. | Можливі причини: Тріснутий шланг; Клапан вентиляції картера; Прокладка колектора | " +
        "Що робити: Збережіть звіт.: Усуньте причину.: Поїздіть і перевірте ще раз. | Підсумок збережено в історії сесій.",
    );
    // An air leak in one row alone: its cylinders are named, where the data know them.
    const rows = rowsOfCylinders([learned(2.3, 0), learned(1.6, 0)], [learned(12.5, 1), learned(3.1, 0)]).map((row, at) => ({ ...row, cylinders: at === 1 ? [2, 4, 6] : [1, 3, 5] }));
    expect(told(mixture({ finding: "LEAN", rows, off: { ...LEAK, rows: [2], value: 12.5 } }))).toContain(
      "Схоже на підсмокт повітря | Це ряд 2, циліндри 2, 4 і 6. На холостому ходу двигун додає +12,5 % палива, норма до +9, а на обертах усе гаразд. Ряд 1 у нормі.",
    );
    expect(told(starved({ rows: starved().rows.map((row, at) => ({ ...row, cylinders: at === 1 ? [2, 4, 6, 8] : [1, 3, 5, 7] })) }))).toContain("Ряд 2: бідна суміш | Це циліндри 2, 4, 6 і 8. Що більше");
    // Rich, and at once in both rows and in both measurements.
    const rich = mixture({ finding: "RICH", rows: rowsOfCylinders([learned(-15.6, -2), learned(-14.1, -1)], [learned(-14.8, -1), learned(-13.3, 0)]), off: { ...LEAK, rows: [1, 2], place: "EVERYWHERE", value: -15.6, limit: -13 } });
    expect(told(rich)).toContain("Багата суміш | І на холостому ходу, і на обертах двигун забирає до −15,6 % палива, норма до −13.");
  });

  it("says of a mixture only a little off that it may still wait, and of what the engine does at this moment that it is of this moment", () => {
    const mild = memory({ finding: "LEAN", rows: rowsOfCylinders([1, 2, 3, 9.4, 11.7].map((one) => learned(one)), [1, 2, 2, 3, 3].map((one) => learned(one))), off: { ...OFF, mark: "ATTENTION", rows: [1], value: 11.7 } });
    expect(told(mild)).toContain("Ряд 1: бідна суміш | Що більше навантаження, то більше палива додає двигун: до +11,7 %, норма до +8,5. Ряд 2 у нормі. До 15 % ремонт може ще не знадобитися.");
    const present = mixture({ finding: "RICH", rows: rowsOfCylinders([learned(1.6, -9.4, "BAD"), learned(0.8, 0)]), off: { ...LEAK, value: -9.4, limit: -5, isOfNow: true }, apart: null });
    expect(told(present)).toContain("Багата суміш | Саме зараз двигун забирає −9,4 % палива, норма до −5. Навчене ще в нормі.");
    // The bar of what was learned is in order: the cross stands on the number of this moment.
    expect(barsOf(present).columns[0].cells[0]).toMatchObject({ tone: "", now: { figure: "−9,4", isOff: true }, note: "багата" });
  });

  it("goes by the words of the drawings for the other ends: rows apart, after the catalyst, still learning, both ways", () => {
    expect(told(memory({ finding: "ROWS_APART", apart: { mark: "BAD", value: 6.2, usual: 3, row: 2 } }))).toContain("Ряди різняться | Кожен ряд у межах норми, але різниця між ними 6,2 %, норма до 3. Шукайте причину в ряду 2.");
    expect(told(memory({ finding: "AFTER_CATALYST", after: { mark: "BAD", value: -1.8, usual: 1, row: 1 } }))).toContain(
      "Поправка після каталізатора завелика | Сама суміш у нормі, а от тонка поправка після каталізатора −1,8 %, норма до 1. | Можливі причини: Старий датчик кисню; Каталізатор зношується; Вихлоп пропускає між датчиками кисню",
    );
    const young = older({ finding: "LEARNING", off: null, rows: rowsOfCylinders([...field(1.2, null, null, null), ...Array(3).fill(field(null, null, null, null)).flat()], Array(4).fill(field(null, null, null, null)).flat()) });
    expect(told(young)).toBe("Двигун ще вчиться | Навчено 1 з 32 ділянок: цього замало, щоб судити про суміш. | Що робити: Поїздіть як звичайно, на різних обертах і з різним навантаженням.: Тоді повторіть перевірку.");
    const both = older({ finding: "LEAN_AND_RICH", off: { ...OFF, rows: [1, 2], place: "PART", isGoodElsewhere: false, value: -19.3, limit: -8.5 } });
    expect(told(both)).toContain("Суміш то бідна, то багата | Найдалі від норми −19,3 %, норма до −8,5.");
    // Two groups of three in one line are called rows, and that is said once all is in order.
    const three = memory({ loads: 3, speeds: [{ from: null, to: 1300 }, { from: 1300, to: 3000 }, { from: 3000, to: null }], inLine: 3, counts: false, rows: rowsOfCylinders(field(3.1, 1.8, 0.7, 0.9, 1.6, 2.2, 1.4, 2.0, 2.6), field(1.9, 0.9, -0.2, -0.4, 0.6, 1.3, 0.8, 1.1, 1.9)) });
    expect(told(three)).toContain("Суміш у нормі | Обидва ряди в межах за всіх обертів і навантажень. Найдалі від нуля ряд 1: +3,1 %, норма до +8,5. Циліндри тут стоять в одну лінію, а рядами звуться дві групи по три.");
    expect(tilesOf(three)[2]).toMatchObject({ title: "Різниця між рядами", figure: "2,3\u00a0%" });
    expect(factsOf(three, [])[1]).toMatchObject({ mark: "LEARNING", words: "Скільки вже навчено, цей двигун не каже" });
    expect(fieldsOf(three).rows.map(({ note }) => note)).toEqual(["три циліндри", "три циліндри"]);
    expect(fieldsOf(three).speeds.map(plain)).toEqual(["до 1 300", "1 300–3 000", "понад 3 000"]);
  });

  it("does not say that all is well where nothing was learned, half was measured, or the block did not tell", () => {
    const empty = memory({ rows: rowsOfCylinders(Array(5).fill(learned(0)), Array(5).fill(learned(0))) });
    expect(told(empty)).toContain("Поправок немає зовсім. Якщо пам’ять двигуна недавно скидали, поїздіть і перевірте ще раз.");
    const half = mixture({ verdict: "ENDED", rows: rowsOfCylinders([learned(3.1, 0.8), learned(null)]), apart: null });
    expect(told(half, [], true)).toBe("Виміряно лише холостий хід | Тут суміш у нормі. Брак палива видно на обертах, тож повторіть перевірку до кінця.");
    expect(factsOf(half, null)).toMatchObject([{ mark: "WAITING", note: "не прочитано" }, { mark: "WAITING", words: "Виміряно 1 з 2", note: "не до кінця" }]);
    const none = rowsOfCylinders([learned(null, null, "SILENT"), learned(null, null, "SILENT")]);
    expect(told(mixture({ finding: "NOT_TOLD", rows: none, apart: null }))).toContain("Блок двигуна не каже | Скільки палива він додає чи забирає, блок не відповів.");
    expect(told(mixture({ finding: null, verdict: "NO_ANSWER", rows: none }))).toBe("Блок двигуна не відповідає | Перевірте кабель і запалювання, тоді повторіть.");
    expect(told(mixture({ finding: null, verdict: "ENDED" }))).toBe("Перевірку зупинено | Натисніть «Повторити», щоб почати її знову.");
    expect(told(leaking({ verdict: "NO_ANSWER" }))).toContain("Блок двигуна перестав відповідати: це останні числа.");
    expect(told("failed")).toContain("Перевірка не почалася");
    expect(told(null)).toBe("Зчитую, скільки палива двигун додає чи забирає.");
    // In order now, and yet the block keeps a code of it.
    expect(told(mixture(), ["P0171"])).toContain("У блоці двигуна є коди про суміш: Зараз вона в нормі, тож вони могли лишитися з минулого.");
  });

  it("says what the person does at this very moment, and has a cross on the one number it speaks of", () => {
    const at = (hint: FuelTrimHint, more: Partial<FuelTrimLead> = {}) => {
      const check = measuring({ lead: lead(hint, more), moment: { revs: now(900), coolant: now(60, 75), fuel: now(3, 5), inHand: false } });
      const crossed = tilesOf(check).filter((one) => one.mark === "BAD").map((one) => plain(`${one.title}: ${one.words}`));
      return [told(check).split(" | ")[2], ...crossed];
    };
    expect(at("START_THE_ENGINE")).toEqual(["[NEXT] Заведіть двигун: надворі або з відчиненими воротами", "Оберти: двигун працює"]);
    expect(at("ADD_FUEL")).toEqual(["[BAD] Заправте авто: для перевірки в баку замало палива", "Паливо в баку: треба понад 5 %"]);
    expect(at("WARM_UP")).toEqual(["[BAD] Прогрійте двигун: треба понад 75 °C", "Двигун: треба понад 75 °C"]);
    expect(at("LET_IT_IDLE")).toEqual(["[BAD] Відпустіть педаль: треба холостий хід", "Оберти: треба холостий хід"]);
    expect(at("MORE_REVS", { atSpeed: true })).toEqual(["[NEXT] Додайте обертів: до 2 000, важіль у P або N", "Оберти: треба 2 000"]);
    expect(at("FEWER_REVS", { atSpeed: true })).toEqual(["[BAD] Зменшіть оберти: до 2 000, важіль у P або N", "Оберти: треба 2 000"]);
    expect(at("WAIT_FOR_THE_SENSORS")).toEqual(["[NEXT] Зачекайте трохи: датчики кисню ще не регулюють суміш", "Суміш: за датчиками кисню"]);
    expect(at("MEND_THE_SENSORS")).toEqual(["[BAD] Двигун не регулює суміш: він сам знайшов несправність: спершу коди", "Суміш: за датчиками кисню"]);
    expect(at("HOLD", { secondsLeft: 21 })).toEqual(["[GOOD] Не чіпайте педаль: ще 21 секунду"]);
    expect(told(measuring({ lead: lead("MEND_THE_SENSORS") }))).toContain("Чому не міряємо: Без датчиків кисню двигун не знає, скільки палива бракує, і поправок не робить.");
  });

  it("stands every number on one scale, and says in a word what is off", () => {
    const limits = { min: -8.5, max: 8.5, repair: 15 };
    expect(cellOf(learned(12.5), limits, false)).toMatchObject({ tone: "warn", figure: "+12,5", note: "бідна", bar: { top: 25, height: 25, isUp: true } });
    expect(cellOf(learned(-31), limits, false)).toMatchObject({ tone: "bad", figure: "−31,0", note: "багата", bar: { top: 50, height: 50, isUp: false } });
    expect(cellOf(learned(0), limits, false)).toMatchObject({ tone: "", figure: "0,0", note: null, bar: { height: 0 } });
    expect(cellOf(learned(null), limits, true)).toMatchObject({ tone: "none", figure: "—", note: "зчитую…", bar: null });
    expect(cellOf(learned(3, null, "LEARNING"), limits, false)).toMatchObject({ tone: "young", figure: "+3,0", note: "ще вчиться" });
    expect(barsOf(mixture()).ticks.map(([, words]) => plain(words))).toEqual(["+25 %", "+9", "0", "−13", "−25 %"]);
    expect(legendOf(mixture()).map(({ words }) => words)).toEqual(["норма", "0 — двигун нічого не виправляє."]);
  });

  it("puts what it found into one line, and every number into the report's table", () => {
    expect([starved(), older(), leaking(), mixture(), mixture({ verdict: "ENDED" })].map((one) => plain(endOfFuelTrim(kept(one))))).toEqual([
      "ряд 2: бідна, +17,4 %, норма до +8,5",
      "бідна, +19,3 %, норма до +8,5",
      "бідна, +13,3 %, норма до +9",
      "у нормі",
      "",
    ]);
    const table = tableOf(kept(older()));
    expect(table.head.map(plain)).toEqual(["Навантаження", "615–900 об/хв", "900–1 800 об/хв", "1 800–3 000 об/хв", "понад 3 000 об/хв"]);
    expect(table.lines[3].map(plain)).toEqual(["Ряд 1, найбільше", "не навчено", "+1,2 %", "+0,8 %", "+1,9 %"]);
    expect(tableOf(kept(mixture())).head.map(plain)).toEqual(["Режим", "Холостий хід", "2 000 об/хв"]);
  });

  it("is said in one language at a time", () => {
    act(() => setLanguage("en"));
    expect(told(starved())).toContain("Bank 2: the mixture is lean | The greater the load, the more fuel the engine adds: up to +17.4 %, and up to +8.5 is allowed. Bank 1 is in order.");
    expect(told(measuring())).toContain("[GOOD] Hold 2,000 rpm: 20 seconds to go, lever in P or N");
    act(() => setLanguage("ru"));
    expect(told(leaking())).toContain("Похоже на подсос воздуха | На холостом ходу двигатель добавляет +13,3 % топлива, норма до +9, а на оборотах всё в порядке.");
    expect(told(measuring())).toContain("[GOOD] Держите 2 000 оборотов: ещё 20 секунд, рычаг в P или N");
  });
});
