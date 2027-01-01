import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";
import { App } from "./App";
import { CarSession, type Pace } from "./session";
import { fake, keptOf, OTHER, VIN, type Fake } from "./test/fake";
import { setLanguage } from "./words";

/** What the card of the data opens beside them (ADR-0050): the owner's «Так, будуємо» of 2026-12-31. */
const QUICK: Pace = { watch: 5, follow: 1, askAgain: 5, askFor: 20, volts: 5, restart: 1 };
const open = (car: Fake) => render(<App session={new CarSession(car.core, QUICK)} />);
const checked = () => screen.findByText(/прочитано \d+/);
const key = (name: string | RegExp) => screen.getByRole("button", { name });
const tile = (label: string) => screen.getByText(label, { selector: ".stat .eyebrow" }).closest(".stat") as HTMLElement;
const plain = (text: string | null | undefined) => (text ?? "").replaceAll("\u00a0", " ");
const rows = () => within(screen.getByRole("table")).getAllByRole("row").slice(1);
const groups = () => rows().filter((row) => row.classList.contains("grp")).map((row) => plain(row.textContent));
const inWindow = (name: string | RegExp) => within(screen.getByRole("dialog")).getByRole("button", { name });

const day = (at: number, hour = 10) => new Date(2026, 10, at, hour);
/** Three cars: the one on the cable twice, another with its number, and one that named none. */
const EVERY = [
  keptOf(day(20), OTHER, "MY12", [["PCM", "P0335-00"]]),
  keptOf(day(14), VIN, "MY10", [["PCM", "P0171-00"], ["RLM", "B1A11-13"]]),
  keptOf(day(12), null, "MY05", []),
  keptOf(day(3), VIN, "MY10", [["PCM", "P0171-00"]]),
];

beforeEach(() => {
  window.localStorage.clear();
  act(() => setLanguage("uk"));
});

describe("a card of Professional", () => {
  it("opens what is closed to others: the learned values are run, and nothing leads to Pro", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", edition: "PROFESSIONAL" });
    open(car);
    await checked();
    expect(document.querySelector(".brand .ed")).toHaveTextContent("PRO");
    expect(screen.queryByRole("button", { name: "Перейти на Pro" })).toBeNull();
    fireEvent.click(key("Тести та сервіс"));
    const learned = screen.getAllByRole("row").find((row) => /Скидання адаптацій/.test(row.textContent ?? "")) as HTMLElement;
    expect(learned).not.toHaveTextContent("PRO");
    fireEvent.click(within(learned).getByRole("button", { name: "Деталі" }));
    expect(screen.queryByText("Ця процедура — у Pro.")).toBeNull();
    fireEvent.click(key("Запустити"));
    fireEvent.click(inWindow("Запустити"));
    await waitFor(() => expect(car.asked).toContain("consent off"));
    expect(car.requests.routines).toHaveLength(1);
  });

  it("is remembered, so that the window does not begin as another edition's; one of what is free ends that", async () => {
    const pro = open(fake({ edition: "PROFESSIONAL" }));
    await waitFor(() => expect(document.querySelector(".brand .ed")).toHaveTextContent("PRO"));
    pro.unmount();
    const free = open(fake());
    expect(document.querySelector(".brand .ed")).toHaveTextContent("PRO");
    await waitFor(() => expect(document.querySelector(".brand .ed")).toHaveTextContent("FREE"));
    free.unmount();
    open(fake());
    expect(document.querySelector(".brand .ed")).toHaveTextContent("FREE");
  });
});

describe("every car's sessions", () => {
  it("are listed by the car, found by a number or a code, and opened with their codes' words", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", edition: "PROFESSIONAL", every: EVERY });
    open(car);
    await checked();
    fireEvent.click(key("Історія сесій"));
    // This car's own first, as before.
    expect(key("Це авто")).toHaveAttribute("aria-pressed", "true");
    fireEvent.click(key("Усі авто"));
    await waitFor(() => expect(groups()).toHaveLength(3));
    // The car whose last session is the newest is first: this one's is under way.
    expect(groups()).toEqual([
      `Land Rover Discovery 4 · 2011 · ${VIN} · 3 сесії`,
      `Land Rover Discovery 4 · 2012 · ${OTHER} · 1 сесія`,
      "Land Rover Discovery 3 · 2005–2009 · VIN не прочитано · 1 сесія",
    ]);
    expect(rows()[1]).toHaveTextContent("ця сесія");
    expect(tile("Сесій")).toHaveTextContent(/5.*на цьому комп’ютері/);
    expect(tile("Авто")).toHaveTextContent(/2.*ще 1 без VIN/);
    expect(tile("Авто з кодами")).toHaveTextContent(/2.*за останньою сесією кожного/);
    const search = screen.getByRole("searchbox", { name: "Пошук у сесіях" });
    fireEvent.change(search, { target: { value: OTHER.slice(-6).toLowerCase() } });
    expect(groups()).toEqual([expect.stringContaining(OTHER)]);
    // A code leaves the sessions that had it.
    fireEvent.change(search, { target: { value: "discovery b1a11" } });
    expect(groups()).toEqual([`Land Rover Discovery 4 · 2011 · ${VIN} · 1 сесія`]);
    fireEvent.change(search, { target: { value: "jaguar" } });
    expect(screen.getByText("Нічого не знайдено.")).toBeVisible();
    fireEvent.change(search, { target: { value: "2012" } });
    fireEvent.click(within(rows()[1]).getByRole("button", { name: "Деталі" }));
    // The words of its codes are in its own car's data: they are asked for as it is opened, and its report with them.
    expect(await screen.findByText(/PCM · P0335-00 — The words of P0335/)).toBeVisible();
    expect(car.asked.filter((one) => one.startsWith("session "))).toEqual([`session ${day(20).getTime()}`]);
    fireEvent.click(key("Відкрити звіт"));
    const report = screen.getByRole("dialog");
    expect(within(report).getByText(/Звіт сесії · 20 листопада 2026/)).toBeVisible();
    expect(plain(report.querySelector("#dlgdesc")?.textContent)).toBe(`Land Rover Discovery 4 3,0 V6 · 2012 · L319VIN: ${OTHER}`);
    expect(within(report).getByText(/The words of P0335/)).toBeVisible();
    // Another car's session is read, and not told of as this one's: nothing is asked of the car on the cable for it.
    expect(within(report).queryByRole("button", { name: "Перед купівлею" })).toBeNull();
    expect(within(report).queryByRole("button", { name: "Зберегти файл сесії" })).toBeNull();
    expect(inWindow("Друк / зберегти PDF")).toBeEnabled();
  });

  it("stand side by side with the one before of the same car", async () => {
    open(fake({ cable: "ADAPTER_DETECTED", edition: "PROFESSIONAL", every: EVERY }));
    await checked();
    fireEvent.click(key("Історія сесій"));
    fireEvent.click(key("Усі авто"));
    await waitFor(() => expect(rows()).toHaveLength(8));
    fireEvent.click(within(rows()[2]).getByRole("button", { name: "Деталі" }));
    await waitFor(() => expect(key("Порівняти з попередньою")).toBeEnabled());
    fireEvent.click(key("Порівняти з попередньою"));
    expect(rows().map((row) => row.textContent)).toEqual([
      // The block was not among those that answered then; its name is ours, and the code's words are its car's.
      expect.stringMatching(/^RLMПневмопідвіскаB1A11-13The words of B1A11.*невідомо: тоді блок не дав кодів$/),
      expect.stringMatching(/^PCMДвигунP0171-00.*без змін$/),
    ]);
    fireEvent.click(key("← Повернутися до переліку сесій"));
    await waitFor(() => expect(groups()).toHaveLength(3));
  });

  it("open without a car, and this car's own once it has been checked", async () => {
    const car = fake({ edition: "PROFESSIONAL", every: EVERY });
    open(car);
    await waitFor(() => expect(key("Історія сесій")).not.toHaveClass("closed"));
    fireEvent.click(key("Історія сесій"));
    await waitFor(() => expect(groups()).toHaveLength(3));
    // What is this car's waits for the car, and a press says the steps to it.
    fireEvent.click(key(/^Це авто/));
    expect(within(screen.getByRole("dialog")).getByText("Під’єднайте кабель")).toBeVisible();
    expect(screen.getByRole("dialog")).toHaveTextContent("Сесії цього авто відкриються самі, щойно все буде готово.");
    car.set({ cable: "ADAPTER_DETECTED" });
    // Once the car was checked its own sessions open by themselves.
    await waitFor(() => expect(key("Це авто")).toHaveAttribute("aria-pressed", "true"));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(groups()).toEqual([]);
  });

  it("are not opened to whoever has what is free, nor asked for", async () => {
    const car = fake({ every: EVERY });
    open(car);
    await screen.findByRole("heading", { name: "Під’єднайте кабель" });
    expect(key(/^Історія сесій/)).toHaveClass("closed");
    car.set({ cable: "ADAPTER_DETECTED" });
    await checked();
    fireEvent.click(key("Історія сесій"));
    fireEvent.click(key("Усі авто · PRO"));
    expect(within(screen.getByRole("dialog")).getByText("Що дає перехід на Pro")).toBeVisible();
    expect(car.asked.filter((one) => /^(every|any) session|^session \d/.test(one))).toEqual([]);
  });

  it("say so where they could not be read, or there are none", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", edition: "PROFESSIONAL", historyFails: true });
    open(car);
    await checked();
    fireEvent.click(key("Історія сесій"));
    fireEvent.click(key("Усі авто"));
    expect((await screen.findAllByText(/Минулі сесії не вдалося прочитати/))[0]).toBeVisible();
    // The one under way is here all the same.
    expect(groups()).toEqual([`Land Rover Discovery 4 · 2011 · ${VIN} · 1 сесія`]);
  });
});
