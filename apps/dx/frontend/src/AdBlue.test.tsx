import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";
import { chartOf, codesOf, endOfAdBlue, factsOf, figuresOfAdBlue, orderOf, tankOf, tilesOf } from "./adblueView";
import { App } from "./App";
import type { AdBlueFault, AdBlueHint, AdBlueLevel, AdBlueSnapshot, KeptAdBlue, KeptSession } from "./contracts.generated";
import { PAGES, type PageId } from "./pages";
import { CarSession, type Pace } from "./session";
import { advice, causes, code, complaint, driving, exhaust, fake, line, now, read, type Fake } from "./test/fake";
import { setLanguage } from "./words";

/** «AdBlue» (ADR-0059; the owner's «Так, будуємо» of 2026-12-29): how much is in the tank, and the drive for the catalyst. */
const QUICK: Pace = { watch: 5, follow: 1, askAgain: 5, askFor: 20, volts: 5, restart: 1 };
let session: CarSession;
const checked = async (more: Parameters<typeof fake>[0] = {}): Promise<Fake> => {
  const car = fake({ cable: "ADAPTER_DETECTED", answers: { PCM: read("PCM", { dtcs: [] }) }, ...more });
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
const facts = () => [...document.querySelectorAll(".adpanel .gbfacts p")].map((one) => plain([one.firstChild, one.querySelector("small")].map((part) => part?.textContent).join(" | ")));

const WARNS: AdBlueFault = { code: "P2BAF", says: "WARNING", inForce: true };
const GONE: AdBlueFault = { ...WARNS, inForce: false };
const tank = (more: Partial<AdBlueLevel>): AdBlueLevel => ({ litres: 15.2, full: 16, orFull: null, room: 0.8, settlesIn: 0, isFromBefore: false, ...more });
/** Standing: there is enough of it, and the car warns all the same. */
const warning = (more: Partial<AdBlueSnapshot> = {}) => exhaust({ finding: "DRIVE_NEEDED", level: tank({}), faults: [WARNS], catalyst: "NOT_TRIED", ...more });
/** The drive has come to its end by the engine's own word. */
const driven = (more: Partial<AdBlueSnapshot> = {}) =>
  driving({ seconds: 1100, storingSeconds: 330 }, { state: "FINISHED", verdict: "DONE", finding: "CATALYST_GOOD", faults: [GONE], catalyst: "TRIED", ...more });

/** What the quarter says, in one line, without a car to ask. */
const told = (check: AdBlueSnapshot | "failed" | null, isKept = false) => {
  const { big, text, now: moment, todo, foot } = orderOf(check, isKept);
  const steps = todo.map((one) => [one.title, one.text, ...one.steps, one.start && `<${one.start.words}${one.start.isMain ? "!" : ""}>`, one.page && `→ ${one.page}`].filter(Boolean).join(": "));
  return plain([big, text, moment && `[${moment.mark}] ${moment.title}: ${moment.text}`, ...steps, foot].filter(Boolean).join(" | "));
};

beforeEach(() => {
  window.localStorage.clear();
  act(() => setLanguage("uk"));
});

describe("the fluid that cleans the exhaust (ADR-0059)", () => {
  it.each([
    ["NO_CHECK", "Для цього авто такої перевірки немає", /лише для дизелів від 2015 року/],
    ["NOT_IN_DATA", "Перевірки AdBlue в даних ще немає", /старші за програму/],
    ["NOT_FITTED", "Бака AdBlue в цьому авто немає", /Так каже його двигун/],
  ] as const)("is closed where there is nothing to show, and says why: %s", async (offer, head, words) => {
    const car = await checked({ adblueOffer: () => offer });
    expect(menu("adblue")).toHaveClass("closed");
    fireEvent.click(menu("adblue"));
    const window = within(screen.getByRole("dialog"));
    expect(window.getByRole("heading")).toHaveTextContent(head);
    expect(window.getByText(words)).toBeVisible();
    expect(car.asked).not.toContain("adblue");
  });

  it("says how much is in the tank and how much more goes in", async () => {
    const car = await checked({ adblue: exhaust({ state: "RUNNING", verdict: null, finding: null, level: tank({ litres: 11.4, full: 18.2, room: 6.8, settlesIn: 21 }) }) });
    fireEvent.click(menu("adblue"));
    await waitFor(() => expect(said()).toBe("ПідсумокЗупинитиМіряю рівеньДатчикові треба пів хвилини після ввімкнення запалювання. Лишилося 21 с."));
    car.set({ adblue: exhaust() });
    await waitFor(() => expect(said()).toContain("Можна долити 6,8 л"));
    expect(tiles()).toEqual([
      "Рідина в баку | замерзає при −11 °C | 14 °C",
      "Каталізатор | у дорозі 205–300 | 21 °C",
      "Запас аміаку | у каталізаторі | 3,1",
      "Час у дорозі | поїздка не потрібна | —",
    ]);
    expect(said()).toBe(
      "ПідсумокПовторитиМожна долити 6,8 лБільше не лийте: переповнений бак датчик не міряє." +
        "Як долитиВимкніть запалювання.Долийте AdBlue.Увімкніть запалювання й натисніть «Повторити».КаталізаторДвигун уже перевірив його сам, попереджень немає.Підсумок збережено в історії сесій.",
    );
    expect(plain(screen.getByRole("img", { name: /У баку/ }).getAttribute("aria-label"))).toBe("У баку 11,4 л, повний 18,2 л. Можна долити 6,8 л.");
    expect(facts()).toEqual([
      "Коди про AdBlue | у блоці двигуна їх немає",
      "Тиск AdBlue | з’явиться в дорозі",
      "Датчики NOx | прогріються в дорозі",
      "Режим двигуна | двигун стоїть",
      "Накопичення аміаку | почнеться в дорозі",
    ]);
    // Nothing here asks for the drive.
    expect(screen.queryByRole("button", { name: "Почати поїздку" })).toBeNull();
    expect(car.asked).not.toContain("adblue drive");
  });

  it("leads the person along the drive the warning asks for, until the engine itself says that it has tried the catalyst", async () => {
    const car = await checked({ adblue: warning() });
    fireEvent.click(menu("adblue"));
    await waitFor(() => expect(said()).toContain("Потрібна поїздка"));
    expect(facts()[0]).toBe("Код P2BAF | попередження про AdBlue");
    expect(tiles()[3]).toBe("Час у дорозі | звичайно до 20 хвилин | —");
    car.set({ adblue: driving() });
    fireEvent.click(key("Почати поїздку"));
    await waitFor(() => expect(said()).toContain("Їдьте так само"));
    expect(car.asked.filter((what) => what.startsWith("adblue"))).toEqual(["adblue", "adblue drive"]);
    expect(said()).toBe(
      "ПідсумокЗупинитиЇдьте так самоТочка в зоні. Ще 3 хвилини, і каталізатор почне накопичувати аміак.Тримайте 65–80 км/годрівно, без різких розгонів" +
        "Чим закінчитьсяДвигун перевірить каталізатор, і попередження згасне. Сторінка скаже, коли.",
    );
    expect(tiles().slice(1)).toEqual(["Каталізатор | ✓треба 205–300 | 238 °C", "Запас аміаку | ✓треба 2,2–4,0 | 2,6", "Час у дорозі | звичайно до 20 хвилин | 12:40"]);
    // On the road their names stay as they are, and their states alone change: nothing under the map moves.
    expect(facts().slice(1)).toEqual([
      "Тиск AdBlue | є, рідина подається",
      "Датчики NOx | прогрілися, працюють",
      "Режим двигуна | звичайний",
      "Накопичення аміаку | у зоні 4 з 7 хвилин",
    ]);
    car.set({ adblue: driven() });
    await waitFor(() => expect(said()).toContain("Каталізатор у порядку"));
    expect(facts()[0]).toBe("Код P2BAF | уже не діє, можна стерти");
    expect(tiles()[3]).toBe("Час у дорозі | поїздку закінчено | 18:20");
    fireEvent.click(key("Звіт перевірки"));
    const report = screen.getByRole("dialog");
    expect(plain(report.textContent)).toContain("AdBlue: каталізатор у порядку.");
    const rows = [...report.querySelectorAll("tr")].map((one) => [...one.children].map((each) => plain(each.textContent)).join(" | "));
    expect(rows).toEqual(expect.arrayContaining(["У баку до поїздки | 15,2 л", "Повний бак | 16,0 л", "Коди про AdBlue | P2BAF (уже не діє)", "Час у дорозі | 18:20"]));
    fireEvent.click(within(report).getByRole("button", { name: "Закрити" }));
    fireEvent.click(within(document.querySelector(".spdo") as HTMLElement).getByRole("button", { name: "Несправності" }));
    expect(title()).toBe("Коди несправностей");
    expect(heads()[0]).toBe("← Повернутися до AdBlue");
    fireEvent.click(key("← Повернутися до AdBlue"));
    expect(said()).toContain("Каталізатор у порядку");
    // «Повторити» is the level again, and not the drive.
    car.set({ adblue: exhaust({ finding: "ENOUGH", level: tank({ litres: 15.9, room: 0.1 }) }) });
    fireEvent.click(key("Повторити"));
    await waitFor(() => expect(said()).toContain("AdBlue досить"));
    expect(car.asked.filter((what) => what.startsWith("adblue"))).toEqual(["adblue", "adblue drive", "adblue"]);
  });

  it("closes when the engine says that it has no such tank", async () => {
    await checked({ adblue: exhaust({ finding: "NOT_FITTED", level: null, faults: null }) });
    expect(menu("adblue")).not.toHaveClass("closed");
    fireEvent.click(menu("adblue"));
    await waitFor(() => expect(menu("adblue")).toHaveClass("closed"));
    expect(document.querySelector(".panel.closed h3")).toHaveTextContent("Бака AdBlue в цьому авто немає");
  });

  it("does not take a drive for one that goes on when the cable is out", async () => {
    const car = await checked({ adblue: warning() });
    fireEvent.click(menu("adblue"));
    await waitFor(() => expect(said()).toContain("Потрібна поїздка"));
    car.set({ adblue: driving() });
    fireEvent.click(key("Почати поїздку"));
    await waitFor(() => expect(said()).toContain("Їдьте так само"));
    car.set({ cable: "NO_ADAPTER" });
    await waitFor(() => expect(said()).toContain("Блок двигуна не відповідаєПоїздку перервано."));
    expect(key("Почати поїздку")).toBeDisabled();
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
      fuelTrim: null,
      adblue: { finding: "DRIVE_NEEDED", level: tank({}), faults: [WARNS], drove: null },
      timingChain: null,
      crashRecords: null,
      alarmMemory: null,
      terrainModes: null,
      mayBeGateway: [],
      writtenBy: null,
    };
    await checked({ history: { kept: true, sessions: [earlier], unreadable: 0 } });
    fireEvent.click(menu("adblue"));
    await waitFor(() => expect(said()).toContain("Можна долити"));
    fireEvent.click(menu("sessions"));
    await waitFor(() => expect(document.querySelectorAll("tbody tr").length).toBeGreaterThan(1));
    const told = () => Object.fromEntries([...document.querySelectorAll(".bfacts dt")].map((dt) => [dt.textContent, plain(dt.nextElementSibling?.textContent)]));
    const details = screen.getAllByRole("button", { name: /^Деталі/ });
    fireEvent.click(details[0]);
    expect(told()).toMatchObject({ AdBlue: "у баку 11,4 л, можна долити 6,8 л", "Що зроблено": expect.stringMatching(/AdBlue$/) });
    fireEvent.click(details[1]);
    expect(told().AdBlue).toBe("у баку 15,2 л, потрібна поїздка");
  });

  it("is opened from the complaint SDD sends here with", async () => {
    await checked({
      answers: { PCM: read("PCM", { dtcs: [code("P2BAF-00")] }) },
      complaints: () => ({ groups: [{ title: line("Двигун", "Engine", "Двигатель"), complaints: [complaint("12", line("Просить AdBlue", "Asks for AdBlue", "Просит AdBlue"), [0])] }] }),
      causes: () => causes([advice("CHECK", "NEXT", { title: line("Рівень AdBlue", "AdBlue level", "Уровень AdBlue"), page: "AD_BLUE" })]),
    });
    fireEvent.click(menu("cause"));
    fireEvent.click(await screen.findByLabelText("Просить AdBlue"));
    fireEvent.click(await screen.findByRole("button", { name: "Відкрити" }));
    expect(title()).toBe("AdBlue");
  });
});

describe("what is said of the fluid", () => {
  it("goes by what stands in the tank first, and by the codes after it", () => {
    expect(told(exhaust({ finding: "ENOUGH", level: tank({ litres: 15.9, room: 0.1 }) }))).toBe("AdBlue досить | У баку 15,9 л, повний 16,0 л. | Каталізатор: Двигун уже перевірив його сам, попереджень немає.");
    expect(told(exhaust({ finding: "ADD_FIRST", level: tank({ litres: 3.1, room: 12.9 }), faults: [{ code: "P203F", says: "LOW", inForce: true }] }))).toContain(
      "Долийте AdBlue | Авто попереджає, що його мало. Можна долити 12,9 л, більше не лийте. | Як долити: Вимкніть запалювання.",
    );
    expect(told(exhaust({ finding: "TOO_FULL", level: tank({ litres: 17.3, room: -1.3 }) }))).toBe("Бак переповнений | У баку 17,3 л, а повний — 16,0 л. Злийте 1,3 л і повторіть.");
    expect(told(exhaust({ finding: "UNSEEN", level: tank({ litres: null, room: null }) }))).toBe(
      "Датчик не бачить рівня | Так буває, коли бак майже порожній або переповнений. | Щойно доливали?: Бак переповнений. Злийте 1 л і повторіть. | " +
        "Давно не доливали?: Долийте 5 л і повторіть. | Знову нічого?: Злийте бак до дна, залийте 5 л і повторіть.",
    );
    expect(told(exhaust({ finding: "SENSOR_OPEN", level: tank({ litres: null, room: null }) }))).toContain("Датчик у баку не під’єднано | І рівень, і температура — нуль: коло датчика розірване.");
    const broken: AdBlueFault[] = [WARNS, { code: "P20E8", says: "FAULT", inForce: true }, { code: "P204F", says: "FAULT", inForce: true }];
    expect(told(exhaust({ finding: "FAULTS", faults: broken }))).toBe(
      "Спершу несправність | Коди P20E8 і P204F: несправність очищення вихлопу. Доки її не усунуто, доливання й поїздка не допоможуть. | → faults",
    );
    // A car SDD has no drive for: its warning is a code to be mended by, and the catalyst is not spoken of.
    expect(told(exhaust({ finding: "FAULTS", faults: [WARNS], hasDrive: false }))).toBe("Авто попереджає про AdBlue | Код P2BAF. Причину шукайте на сторінці «Несправності». | → faults");
    expect(told(exhaust({ hasDrive: false }))).not.toContain("Каталізатор");
  });

  it("offers the drive where the engine has not tried the catalyst yet, and claims nothing of codes that were not read", () => {
    expect(told(exhaust({ catalyst: "NOT_TRIED" }))).toContain("Каталізатор: Після стирання кодів двигун його ще не перевіряв. Попереджень немає, та перевірити можна й зараз, поїздкою.: <Почати поїздку>");
    expect(told(exhaust({ catalyst: "UNTOLD" }))).toContain("Каталізатор: Попереджень немає, тож поїздка не потрібна.");
    expect(told(exhaust({ faults: null }))).toContain("Каталізатор: Кодів двигуна не зчитано: подивіться, чи немає попередження на панелі приладів.");
    expect(codesOf(exhaust({ faults: null }))).toMatchObject({ mark: "SILENT", note: "блок не каже" });
    expect(told(warning())).toBe(
      "Потрібна поїздка | AdBlue досить, та двигун ще не перевірив каталізатор. Він робить це лише в дорозі. | " +
        "Як поїхати: Удвох: ноутбук у пасажира.: Рівно, 65–80 км/год, до 20 хвилин.: Сторінка скаже, коли додати газу чи зменшити.: <Почати поїздку!>",
    );
  });

  it("names both tanks where the car may have either, and says what the larger would still take", () => {
    const either = exhaust({ level: tank({ litres: 6, full: 9.1, orFull: 16, room: 3.1 }) });
    expect(told(either)).toContain("Можна долити 3,1 л | Більше не лийте: переповнений бак датчик не міряє. Бак буває на 9,1 або 16,0 л: якщо у вас більший, увійде ще 6,9 л.");
    expect(plain(tankOf(either.level!).full[1])).toBe("повний 9,1 або 16,0");
    expect(told(exhaust({ finding: "ENOUGH", level: tank({ litres: 9.2, full: 9.1, orFull: 16, room: -0.1 }) }))).toContain("якщо у вас більший, увійде ще 6,8 л.");
  });

  it("says what the driver does at this very moment, and has a cross on the one number it speaks of", () => {
    const cold = { catalyst: now(180, 205, 300), ammonia: now(3.5, 3.3, 4) };
    const hot = { catalyst: now(318, 205, 300), ammonia: now(1.9, 1.4, 2.8) };
    const poor = { catalyst: now(238, 205, 300), ammonia: now(1.7, 2.2, 4) };
    const rich = { catalyst: now(260, 205, 300), ammonia: now(3.4, 1.9, 3) };
    const at = (hint: AdBlueHint, moment: Partial<AdBlueSnapshot["moment"]> = {}) => {
      const check = driving({ hint });
      const seen = { ...check, moment: { ...check.moment, ...moment } };
      const crossed = tilesOf(seen).filter((one) => one.mark === "BAD").map((one) => plain(`${one.title}: ${one.words}`));
      const [big, , moved] = told(seen).split(" | ");
      return [big, moved, ...crossed];
    };
    expect(at("START_THE_ENGINE", { engineRuns: false })).toEqual(["Двигун стоїть", "[NEXT] Заведіть двигун: і рушайте"]);
    expect(at("WARM_UP", { catalyst: now(90, 205, 300) })).toEqual(["Каталізатор прогрівається", "[NEXT] Тримайте 65–80 км/год: рівно, без різких розгонів", "Каталізатор: треба 205–300"]);
    expect(at("MORE_GAS", cold)).toEqual(["Каталізатор ще холодний", "[BAD] Трохи більше газу: 180 °C, треба не менш як 205", "Каталізатор: треба 205–300"]);
    expect(at("LESS_GAS", hot)).toEqual(["Каталізатор надто гарячий", "[BAD] Трохи менше газу: 318 °C, треба не більш як 300", "Каталізатор: треба 205–300"]);
    expect(at("LESS_GAS", poor)).toEqual(["Аміаку замало", "[BAD] Трохи менше газу: запас 1,7, треба не менш як 2,2", "Запас аміаку: треба 2,2–4,0"]);
    expect(at("MORE_GAS", rich)).toEqual(["Аміаку забагато", "[BAD] Трохи більше газу: запас 3,4, треба не більш як 3,0", "Запас аміаку: треба 1,9–3,0"]);
    expect(at("LET_IT_FINISH", { ordinary: false })).toEqual(["Двигун зайнятий іншим", "[NEXT] Їдьте далі: дайте йому закінчити"]);
    expect(at("WAIT_FOR_THE_PRESSURE", { pressure: false })[0]).toBe("Чекаємо на тиск AdBlue");
    expect(at("WAIT_FOR_THE_SENSORS", { sensors: false })[0]).toBe("Чекаємо на датчики NOx");
    expect(at("PRESSURE_LOST", { pressure: false })).toEqual(["Тиск AdBlue зник", "[BAD] Зупиніться: коли це буде безпечно"]);
    expect(at("UNTOLD", { catalyst: now(null), ammonia: now(null) })[0]).toBe("Їдьте рівно");
    expect(at("HOLD_ON", { storing: true })[0]).toBe("Їдьте так само");
    expect(at("SEE_THE_WARNING")).toEqual(["Двигун перевірив каталізатор", "[NEXT] Їдьте далі: ще пів хвилини"]);
    expect(told(driving({ hint: "READING" }))).toBe("Зчитую, що робить двигун.");
    // Time in the zone is spoken of only where there was some.
    expect(told(driving({ hint: "LESS_GAS" }))).toContain("Поза зоною двигун каталізатора не перевірить. Час у зоні не пропав.");
    expect(told(driving({ hint: "MORE_GAS", rightSeconds: 0 }))).not.toContain("Час у зоні");
    // Whole minutes of those gone by; of those to come there is always one.
    expect(told(driving({ rightSeconds: 415 }))).toContain("Ще 1 хвилину, і каталізатор");
    expect(told(driving({ rightSeconds: 430 }))).toContain("Каталізатор ось-ось почне");
    const note = (road: Parameters<typeof driving>[0], storing = false) => plain(factsOf(driving(road, { moment: { ...driving().moment, storing } }))[3].note);
    expect([note({ rightSeconds: 0 }), note({ rightSeconds: 40 }), note({ rightSeconds: 430 }), note({ storingSeconds: 20 }, true), note({ storingSeconds: 190 }, true)]).toEqual([
      "треба 7 хвилин у зоні",
      "у зоні 0 з 7 хвилин",
      "у зоні вже 7 хвилин",
      "щойно почалося",
      "уже 3 хвилини",
    ]);
  });

  it("does not claim an end that nobody has told", () => {
    // Nothing was open when it began: by the instruments alone is the end known, and the person is told so.
    expect(told(driving({ tellsTheEnd: false }))).toContain("Тоді натисніть «Зупинити».");
    const stopped = { state: "FINISHED", verdict: "ENDED", finding: "NOT_FINISHED" } as const;
    expect(told(driving({}, stopped))).toBe("Поїздку зупинено | Двигун ще не перевірив каталізатор. Щоб їхати далі, натисніть «Почати поїздку». | <Почати поїздку!>");
    expect(told(driving({ tellsTheEnd: false }, stopped))).toContain("Поїздку закінчено | Попередження на панелі приладів згасло? Тоді каталізатор у порядку. Якщо ні, їдьте далі.");
    expect(told(driven({ finding: "CAUSE_REMAINS", faults: [WARNS] }))).toContain("Попередження лишилося | Двигун перевірив каталізатор, але авто попереджає й далі. Причину шукайте за кодами. | → faults");
    expect(told(driven(), true)).toBe(
      "Каталізатор у порядку | Двигун перевірив його сам. Попередження має згаснути. | Лишився код P2BAF: Тепер його можна стерти: причини вже немає.: → faults | " +
        "Збережіть звіт | Підсумок збережено в історії сесій.",
    );
    expect(told(driven({ faults: [{ ...GONE, code: "P2BAE" }, GONE] }))).toContain("Лишилися коди P2BAE і P2BAF: Тепер їх можна стерти: причини вже немає.");
    expect(told(driven({ faults: [] }))).not.toContain("стерти");
    expect(told(exhaust({ finding: "NOT_TOLD", level: null }))).toContain("Блок двигуна не каже | Скільки AdBlue в баку, він не відповів.");
    expect(told(exhaust({ finding: null, verdict: "ENDED" }))).toBe("Перевірку зупинено | Натисніть «Повторити», щоб почати її знову.");
    expect(told(exhaust({ finding: null, verdict: "NO_ANSWER", level: null }))).toBe("Блок двигуна не відповідає | Перевірте кабель і запалювання, тоді повторіть.");
    expect(told("failed")).toContain("Перевірка не почалася");
    expect(told(null)).toBe("Зчитую, скільки AdBlue в баку.");
  });

  it("draws the tank by its litres, and the catalyst where it is on the map", () => {
    const shown = tankOf(exhaust().level!);
    expect(shown.marks.map(([, words]) => words)).toEqual(["0", "4", "8", "12", "16"]);
    expect(plain(shown.room?.words)).toBe("6,8 л");
    expect(shown.level![0] + shown.room!.height).toBeCloseTo(shown.full[0]);
    // A little room has no words of its own, and none is drawn over the brim.
    expect(tankOf(tank({})).room).toMatchObject({ words: null });
    expect(tankOf(tank({ litres: 17.3, room: -1.3 })).room).toBeNull();
    expect(tankOf(tank({ litres: 4, full: 9.1, room: 5.1 })).marks.map(([, words]) => words)).toEqual(["0", "2", "4", "6", "8"]);
    expect(chartOf(exhaust())).toMatchObject({ trail: null, dot: { left: 5.25, top: 38, tone: "idle" } });
    const [first] = chartOf(driving()).zone.split(" ");
    expect(first).toBe("51.25,20");
    expect(chartOf(driving()).dot).toMatchObject({ left: 59.5, tone: "" });
    const check = driving({ hint: "LESS_GAS" });
    expect(chartOf({ ...check, moment: { ...check.moment, catalyst: now(318, 205, 300) } }).dot?.tone).toBe("off");
    expect(chartOf({ ...check, moment: { ...check.moment, ammonia: now(null) } }).dot).toBeNull();
  });

  it("puts what it found into one line, and its numbers into the report's table", () => {
    const kept = (check: AdBlueSnapshot): KeptAdBlue => ({ finding: check.finding!, level: check.level, faults: check.faults, drove: check.road?.seconds ?? null });
    const ends = [
      exhaust(),
      exhaust({ finding: "UNSEEN", level: tank({ litres: null, room: null }) }),
      exhaust({ finding: "FAULTS", faults: [{ code: "P20E8", says: "FAULT", inForce: true }] }),
      warning(),
      driven(),
      driven({ finding: "NOT_FINISHED" }),
    ];
    expect(ends.map((one) => plain(endOfAdBlue(kept(one))))).toEqual([
      "у баку 11,4 л, можна долити 6,8 л",
      "датчик не бачить рівня",
      "у баку 11,4 л, несправність: P20E8",
      "у баку 15,2 л, потрібна поїздка",
      "каталізатор у порядку",
      "поїздку не закінчено",
    ]);
    expect(figuresOfAdBlue(kept(ends[1])).lines.map((one) => one.map(plain))).toEqual([["У баку", "датчик не бачить"], ["Повний бак", "16,0 л"], ["Коди про AdBlue", "немає"]]);
    expect(figuresOfAdBlue(null)).toEqual({ head: [], lines: [] });
  });

  it("is said in one language at a time", () => {
    act(() => setLanguage("en"));
    expect(told(exhaust())).toContain("6.8 l may be added | Pour in no more: an overfull tank is not measured. | How to add it: Switch the ignition off.: Add AdBlue.");
    expect(told(driving())).toContain("Drive on just so | The point is in the zone. 3 minutes more, and the catalyst begins to store ammonia. | [NEXT] Keep to 65–80 km/h");
    act(() => setLanguage("ru"));
    expect(told(warning())).toContain("Нужна поездка | AdBlue достаточно, но двигатель ещё не проверил катализатор.");
    expect(told(driving({ rightSeconds: 300 }))).toContain("Точка в зоне. Ещё 2 минуты, и катализатор начнёт накапливать аммиак.");
  });
});
