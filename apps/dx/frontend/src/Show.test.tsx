import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { App } from "./App";
import type { Car } from "./cars";
import { enginesOf } from "./engines";
import { NIGHT_OF_ALARMS } from "./model";
import { CarSession, type Pace } from "./session";
import { beShow } from "./show/show";
import { fake, line, step, whole } from "./test/fake";
import { setLanguage } from "./words";

/** The car the show is of, and one of the two engines it has in the program. */
const CAR: Car = { key: "L319 MY10", programme: "L319", marker: "MY10", make: "Land Rover", model: "Discovery 4", from: 2010, to: 2011 };
const [ENGINE] = enginesOf(CAR);
const QUICK: Pace = { watch: 5, follow: 1, askAgain: 5, askFor: 20, volts: 5, restart: 1 };
const key = (name: string | RegExp) => screen.getByRole("button", { name });
const keys = () => screen.getAllByRole("button").map((one) => one.textContent);
const PADS = whole("pads", line("Заміна колодок", "Pad change", "Замена колодок"), {
  length: 1,
  steps: [step("YOU", "TEXT", { text: [line("Натисніть педаль.", "Press the pedal.", "Нажмите педаль.")] })],
});

beforeEach(() => {
  window.localStorage.clear();
  setLanguage("uk");
  beShow({ car: CAR.key, engine: ENGINE.id, faults: 3, troubles: [NIGHT_OF_ALARMS], whole: { models: 20, complaints: 829, parameters: 3_522 } });
});
afterEach(() => beShow(null));

describe("the window as the show in a browser (ADR-0066)", () => {
  it("offers the one model that was written down, the troubles of it that were, and says how many the program has", async () => {
    render(<App session={new CarSession(fake().core, QUICK)} />);
    fireEvent.click(await screen.findByRole("button", { name: "Цифрова модель" }));
    const catalogue = screen.getByRole("group", { name: "Каталог" });
    await waitFor(() => expect(within(catalogue).getAllByRole("button").length).toBeGreaterThan(1));
    expect(within(catalogue).getAllByRole("button").filter((one) => !(one as HTMLButtonElement).disabled).map((one) => one.textContent)).toEqual(["Discovery 4"]);
    expect(screen.getByText("У показі — одна модель. У програмі їх 20.")).toBeVisible();
    fireEvent.click(within(catalogue).getByRole("button", { name: "Discovery 4" }));
    await screen.findByText("DX перевірить блоки, як у справжньому авто. Числа вигадані.");
    expect(within(screen.getByRole("combobox", { name: "Двигун" })).getAllByRole("option")).toHaveLength(1);
    expect(screen.getAllByRole("radio").map((one) => one.closest("label")?.textContent)).toEqual(["Справне авто", "Несправності", expect.stringContaining("Сигналізація вночі")]);
    expect(screen.getByRole("spinbutton", { name: "Набір несправностей, від 1 до 3" })).toBeVisible();
    // The model is what the show is of: it is not put away.
    expect(keys()).not.toContain("Від’єднати модель");
    fireEvent.click(key("Огляд"));
    expect(document.querySelector(".plate")).toHaveTextContent("Показ у браузері: цифрова модель — не ваше авто · несправності №1");
    fireEvent.click(key("Що це?"));
    expect(screen.getByRole("dialog", { name: "Що таке цифрова модель" })).toHaveTextContent("У браузері відповіді записано заздалегідь, тож авто тут одне. У програмі їх 20.");
  });

  it("leads to the site's own pages in the language chosen, and opens no file of this computer", async () => {
    render(<App session={new CarSession(fake({ cable: "ADAPTER_DETECTED" }).core, QUICK)} />);
    await screen.findByText(/прочитано \d+/);
    expect(screen.getByRole("link", { name: "Завантажити" })).toHaveAttribute("href", "/uk/download");
    expect(screen.getByRole("link", { name: "На сайт" })).toHaveAttribute("href", "/uk");
    fireEvent.click(key("Історія сесій"));
    expect(keys().filter((words) => /файл сесії/.test(words ?? ""))).toEqual([]);
  });

  it("names the service procedures, and leaves their steps to the program", async () => {
    render(<App session={new CarSession(fake({ cable: "ADAPTER_DETECTED", procedures: () => ({ procedures: [PADS], waitingForEngine: 0, byConfiguration: false }) }).core, QUICK)} />);
    await screen.findByText(/прочитано \d+/);
    fireEvent.click(key("Тести та сервіс"));
    fireEvent.click(key("Калібрування та сервіс"));
    fireEvent.click(await screen.findByRole("button", { name: "Деталі" }));
    expect(screen.getByText("Самі кроки — у програмі.")).toBeVisible();
    expect(screen.queryByText("Натисніть педаль.")).toBeNull();
  });
});
