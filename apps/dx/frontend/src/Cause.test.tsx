import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";
import { App } from "./App";
import type { CauseRequest, ComplaintChoice, FaultRecords, SelfTestSummary } from "./contracts.generated";
import { CarSession, type Pace } from "./session";
import { advice, block, causes, code, complaint, DISCOVERY, fake, kept, line, named, read, silent, step, VIN, whole, type Fake } from "./test/fake";
import { setLanguage } from "./words";

const QUICK: Pace = { watch: 5, follow: 1, askAgain: 5, askFor: 20, volts: 5, restart: 1 };
const key = (name: string | RegExp) => screen.getByRole("button", { name });
const rows = () => within(screen.getByRole("table")).getAllByRole("row");
const texts = () => rows().slice(1).map((row) => row.textContent);
const panel = () => document.querySelector(".rtpanel") as HTMLElement;
const tick = (name: string) => fireEvent.click(screen.getByRole("checkbox", { name }));
const type = (words: string) => fireEvent.change(screen.getByRole("textbox", { name: "Пошук скарги" }), { target: { value: words } });
/** The keys at the page's head. */
const atHead = () => [...document.querySelectorAll(".headbtns button")].map((one) => one.textContent);
/** What to check as it stands: the headings, and each row with its number, its kind, its words and its key. */
const told = () =>
  [...panel().querySelectorAll("section > .eyebrow, .causes > li")].map((one) =>
    one.matches(".eyebrow") ? one.textContent : [...one.querySelectorAll(".prno, .who, p, small, button")].map((part) => part.textContent).join(" | "),
  );

// Made up here, as every name and number of them.
const POWER = line("Погано розганяється, бракує потужності", "Poor acceleration and lack of power", "Плохой разгон и снижение мощности");
const NOISE = line("Шум гальм", "Braking system: Noises", "Тормозная система: Шумы");
const LAMP = line("Горить лампа гальм", "Brake lamp: Lamp illuminated", "Лампа тормозов: Лампа горит");
const START = line("Не заводиться", "Will not start", "Не запускается");
/** The places of these codes among those the window asks about. */
const at = ({ codes }: CauseRequest, ...names: string[]) => names.map((name) => codes.findIndex((one) => one.code === name));
const choice = (request: CauseRequest): ComplaintChoice => ({
  groups: [
    {
      title: line("Двигун", "Engine", "Двигатель"),
      complaints: [
        // The system's own line has every code under it, and none of its own.
        complaint("10", line("Двигун: щось не так", "Engine", "Двигатель"), at(request, "P0235-94", "P0401-00"), false),
        complaint("11", POWER, at(request, "P0235-94", "P0401-00")),
        complaint("12", START),
      ],
    },
    { title: line("Гальма", "Brakes", "Тормоза"), complaints: [complaint("20", NOISE), complaint("21", LAMP, at(request, "C0031-11"))] },
  ],
});
const TWO = [code("P0235-94", "2F"), code("P0401-00", "08")];
const checked = {
  cable: "ADAPTER_DETECTED" as const,
  answers: { PCM: read("PCM", { dtcs: TWO }), ABS: read("ABS", { dtcs: [code("C0031-11")] }) },
  records: [kept("PCM", "P0235-94", 200, 53)] as FaultRecords[],
  complaints: choice,
};

/** Opens the page of a car that has been checked, once its list is there. */
async function page(car: Fake, engine?: RegExp): Promise<void> {
  render(<App session={new CarSession(car.core, QUICK)} />);
  // A car that does not name its engine is asked about before anything is read.
  if (engine !== undefined) fireEvent.click(await screen.findByRole("button", { name: engine }));
  await screen.findByText(/прочитано \d+/);
  fireEvent.click(key("Пошук причини"));
  await waitFor(() => expect(screen.queryByText("Складаю перелік скарг…")).toBeNull());
}

beforeEach(() => {
  window.localStorage.clear();
  act(() => setLanguage("uk"));
});

describe("from a complaint to its cause (ADR-0053)", () => {
  it("begins with the complaints the car's codes speak of, and tells what to check in SDD's order", async () => {
    const car = fake({
      ...checked,
      causes: (request) =>
        causes(
          [
            advice("CHECK", "FIRST", { title: line("Датчик наддуву", "Boost sensor", "Датчик наддува"), codes: at(request, "P0235-94") }),
            advice("BULLETIN", "FIRST", { title: line("Ремонт патрубка", "Duct repair", "Ремонт патрубка"), number: "JTB1", codes: at(request, "P0235-94", "P0401-00") }),
            advice("CODE", "FIRST", { codes: at(request, "P0401-00") }),
            advice("BULLETIN", "NEXT", { title: line("Залили бензин", "Petrol in the tank", "Залили бензин"), number: "JTB2" }),
          ],
          {
            codes: at(request, "P0235-94", "P0401-00"),
            notDone: [
              { kind: "SERVICE", title: line("Оновлення програми", "Software update", "Обновление программы") },
              { kind: "SELF_TEST", title: line("Стоянкове гальмо", "Park brake", "Стояночный тормоз") },
            ],
          },
        ),
    });
    await page(car);
    // Only those a code speaks of, and not the engine's own line, which has them all from the lines under it.
    expect(key("За кодами авто")).toHaveAttribute("aria-pressed", "true");
    expect(texts()).toEqual(["Двигун · 1", "Погано розганяється, бракує потужностіP0235-94, P0401-00", "Гальма · 1", "Горить лампа гальмC0031-11"]);
    expect(within(panel()).getByText(/Позначте ліворуч, що не так/)).toBeVisible();
    tick("Погано розганяється, бракує потужності");
    expect(await within(panel()).findByText("Цієї скарги стосуються 2 з 3 кодів авто.")).toBeVisible();
    expect(told()).toEqual([
      "Перевірити спершу",
      "1 | Перевірка | Датчик наддуву | через код P0235-94 · двигун · 53 км тому | Деталі",
      "2 | Бюлетень | Ремонт патрубка | JTB1 · через коди P0235-94 і P0401-00",
      "3 | Код | P0401-00 in English | P0401-00 · двигун",
      "Перевірити потім",
      "4 | Бюлетень | Залили бензин | JTB2 · через саму скаргу",
    ]);
    expect(within(panel()).getByText(/Їхній текст є лише в його сервісі/)).toBeVisible();
    expect(within(panel()).getByText("Оновлення програми, самотест: стоянкове гальмо.")).toBeVisible();
    expect(within(panel()).getByText("ABS C0031-11 — C0031-11 in English")).toBeVisible();
    // The core was asked for the codes with their states, and the car nothing.
    expect(car.asked.filter((what) => /^(complaints|causes)/.test(what))).toEqual([
      "complaints V8NA C0031-11,P0235-94,P0401-00",
      "causes 11 of C0031-11,P0235-94,P0401-00",
    ]);
    // One language at a time.
    fireEvent.click(key("Мова: Українська"));
    fireEvent.click(key("English"));
    expect(within(panel()).getByText("2 of the car’s 3 codes concern this complaint.")).toBeVisible();
    expect((document.body.textContent ?? "").match(/[а-яіїєґ]+/gi) ?? []).toEqual([]);
  });

  it("keeps two complaints beside the title in sight, and lets more of them pass with the list (2026-12-27)", async () => {
    await page(fake({ ...checked, causes: () => causes([advice("BULLETIN", "GENERAL", { title: NOISE, number: "JTB3" })]) }));
    const chips = (where: string) => panel().querySelectorAll(`${where} .causechip`).length;
    tick("Погано розганяється, бракує потужності");
    tick("Горить лампа гальм");
    await waitFor(() => expect(told()).not.toEqual([]));
    expect([chips(".panelhead"), chips("")]).toEqual([2, 2]);
    fireEvent.click(key("Усі скарги"));
    tick("Шум гальм");
    await waitFor(() => expect(chips("")).toBe(3));
    expect(chips(".panelhead")).toBe(0);
  });

  it("finds a complaint by a driver's own words among all of them", async () => {
    await page(fake({ ...checked, causes: () => causes([advice("BULLETIN", "GENERAL", { title: NOISE, number: "JTB3" })]) }));
    type("свистить");
    await waitFor(() => expect(texts()).toEqual(["Гальма · 1", "Шум гальм—"]));
    expect(key("Усі скарги")).toHaveAttribute("aria-pressed", "true");
    type("Не тягне");
    await waitFor(() => expect(texts()).toEqual(["Двигун · 1", expect.stringContaining("бракує потужності")]));
    // All that was typed together, and only then its parts.
    type("не заводиться");
    await waitFor(() => expect(texts()).toEqual(["Двигун · 1", "Не заводиться—"]));
    type("лампа фаркопа");
    await waitFor(() => expect(texts()).toEqual(["Гальма · 1", expect.stringContaining("Горить лампа гальм")]));
    type("фаркоп");
    expect(await screen.findByText(/Такої скарги в переліку немає/)).toBeVisible();
    type("шум");
    tick("Шум гальм");
    expect(await within(panel()).findByText("Жоден з 3 кодів авто цієї скарги не стосується. Ось поради до неї самої.")).toBeVisible();
    expect(told()).toEqual(["Загальні перевірки", "1 | Бюлетень | Шум гальм | JTB3 · через саму скаргу"]);
    // By the car's codes again: nothing is typed any more, and what was chosen stays until it is dropped.
    fireEvent.click(key("За кодами авто"));
    expect(screen.getByRole("textbox", { name: "Пошук скарги" })).toHaveValue("");
    expect(texts()).toHaveLength(4);
    fireEvent.click(within(panel()).getByRole("button", { name: "Прибрати скаргу «Шум гальм»" }));
    expect(within(panel()).getByText(/Позначте ліворуч, що не так/)).toBeVisible();
  });

  it("leads to the code, to the procedure's steps and to the block's own test, and back by a key that says so", async () => {
    const test = (testId: string): SelfTestSummary => ({
      testId,
      name: "On-demand self test",
      timeMs: 5_000,
      timeoutMs: 10_000,
      description: [],
      descriptionTexts: {},
      run: { session: "03", timeMs: 5_000, timeoutMs: 10_000, screen: true, before: [], after: [], occasions: [] },
    } as unknown as SelfTestSummary);
    await page(
      fake({
        ...checked,
        blocks: [block("PCM", { selfTests: [test("202")] }), block("ABS"), block("BCM"), block("HCM", { selfTests: [test("202")] })],
        answers: { ...checked.answers, HCM: silent("HCM") },
        procedures: () => ({
          procedures: [whole("turbo", line("Клапан турбіни", "Turbine valve", "Клапан турбины"), { steps: [step("BLOCK", "ROUTINE", { ecuFamily: "PCM", protected: true })] })],
          waitingForEngine: 0,
          byConfiguration: false,
        }),
        causes: (request) =>
          causes([
            advice("CHECK", "FIRST", { title: line("Датчик наддуву", "Boost sensor", "Датчик наддува"), codes: at(request, "P0235-94") }),
            advice("SERVICE", "FIRST", { title: line("Клапан турбіни", "Turbine valve", "Клапан турбины"), procedure: "turbo", protected: true }),
            advice("SELF_TEST", "GENERAL", { selfTest: { ecuFamily: "PCM", testId: "202" } }),
            advice("SELF_TEST", "GENERAL", { selfTest: { ecuFamily: "HCM", testId: "202" } }),
          ]),
      }),
    );
    tick("Погано розганяється, бракує потужності");
    await waitFor(() => expect(told()).toHaveLength(6));
    expect(told()[2]).toBe("2 | Сервіс | Клапан турбіни | через саму скаргу · потрібен захищений доступ | Відкрити");
    expect(told()[4]).toMatch(/^3 \| Самотест \| Двигун \| через саму скаргу \| Відкрити$/);
    // A block that did not answer has no test to run: it is said, and there is no key.
    expect(told()[5]).toMatch(/^4 \| Самотест \| Фари \| через саму скаргу · блок не відповідає$/);
    const press = (at: number) => fireEvent.click(within(panel()).getAllByRole("button", { name: /Деталі|Відкрити/ })[at]);
    panel().scrollTop = 120;
    press(0);
    expect(screen.getByRole("heading", { name: "Коди несправностей" })).toBeVisible();
    expect(screen.getByText("Коли виник")).toBeVisible();
    // One key leads back, by the name of the page left, and none beside it leads there as the next one (2026-12-27).
    expect(atHead()).toEqual(["← Повернутися до пошуку причини"]);
    fireEvent.click(key("← Повернутися до пошуку причини"));
    // What was chosen is still there, and stands where it stood.
    expect(told()).toHaveLength(6);
    await waitFor(() => expect(panel().scrollTop).toBe(120));
    expect(atHead()).toEqual(["← Несправності", "Модулі / мережа →"]);
    press(1);
    await waitFor(() => expect(within(panel()).getByRole("heading", { name: "Клапан турбіни" })).toBeVisible());
    expect(atHead()).toEqual(["← Повернутися до пошуку причини", "Конфігурація →"]);
    // The menu leads as it always did, and leaves nothing to go back to.
    fireEvent.click(key("Пошук причини"));
    await waitFor(() => expect(told()).toHaveLength(6));
    expect(atHead()).toEqual(["← Несправності", "Модулі / мережа →"]);
    press(2);
    expect(within(panel()).getByRole("heading", { name: "Самотест блоку" })).toBeVisible();
    expect(within(panel()).getByRole("button", { name: "Запустити" })).toBeEnabled();
  });

  it("says that the data have no advice for the engine of this car, and asks again for another one", async () => {
    const identity = named(VIN, { ...DISCOVERY, powertrain: null });
    const car = fake({
      ...checked,
      identity: () => ({ ...identity, decoded: { ...identity.decoded!, attributes: [], suggestedPowertrain: null } }),
      causes: (request) => {
        const codes = at(request, "P0235-94");
        return request.context.powertrain === "V8NA"
          ? causes([], { codes, waitingForEngine: 2 })
          : causes([advice("GUIDE", "NEXT", { title: line("Перевірити наддув", "Check the boost", "Проверить наддув"), codes })], { codes, byConfiguration: true });
      },
    });
    await page(car, /^5,0 л · V8/);
    tick("Погано розганяється, бракує потужності");
    expect(await within(panel()).findByText("Порад саме для цього двигуна в даних немає.")).toBeVisible();
    fireEvent.click(key("Огляд"));
    fireEvent.click(key(/^Двигун 5,0 л/));
    fireEvent.click(key(/^3,0 л · V6 · дизель/));
    await screen.findByText(/прочитано \d+/);
    fireEvent.click(key("Пошук причини"));
    await waitFor(() => expect(told()).toEqual(["Перевірити потім", "1 | Довідка | Перевірити наддув | через код P0235-94"]));
    expect(within(panel()).queryByText(/саме для цього двигуна/)).toBeNull();
    expect(within(panel()).getByText(/його конфігурацію не прочитано/)).toBeVisible();
  });

  it("lists every complaint of a car without codes, and says so", async () => {
    await page(
      fake({
        cable: "ADAPTER_DETECTED",
        answers: {},
        complaints: () => ({ groups: [{ title: line("Гальма", "Brakes", "Тормоза"), complaints: [complaint("20", NOISE), complaint("21", LAMP)] }] }),
        causes: () => causes([]),
      }),
    );
    expect(screen.queryByRole("button", { name: "За кодами авто" })).toBeNull();
    expect(texts()).toEqual(["Гальма · 2", "Шум гальм—", "Горить лампа гальм—"]);
    tick("Шум гальм");
    tick("Горить лампа гальм");
    expect(await within(panel()).findByText("Кодів в авто немає. Порад до них у даних немає.")).toBeVisible();
  });

  it("says that the data has none, and asks again where they could not be read", async () => {
    let there = false;
    const car = fake({ cable: "ADAPTER_DETECTED", complaints: () => (there ? { groups: [] } : null) });
    await page(car);
    expect(await screen.findByText(/Перелік скарг не вдалося прочитати/)).toBeVisible();
    there = true;
    fireEvent.click(key("Огляд"));
    fireEvent.click(key("Пошук причини"));
    expect(await screen.findByText("Для цього авто скарг у даних немає.")).toBeVisible();
  });
});
