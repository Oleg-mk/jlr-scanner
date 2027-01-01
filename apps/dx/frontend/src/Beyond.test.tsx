import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";
import { App } from "./App";
import type { BeyondAnswer, LiveLists } from "./contracts.generated";
import { CarSession, type Pace } from "./session";
import { beyond, fake, type Fake } from "./test/fake";
import { setLanguage } from "./words";

const QUICK: Pace = { watch: 5, follow: 1, askAgain: 5, askFor: 20, volts: 5, restart: 1 };
const key = (name: string | RegExp) => screen.getByRole("button", { name });
const quarter = () => within(document.querySelector("#lvpick") as HTMLElement);

// Made up here, as every name and figure of them: what the engine's block has answered, and its own list beside it.
const answer = (identifier: string, values: Array<[string, string, string, string?]>): BeyondAnswer => ({
  identifier: {
    identifier,
    parameters: values.map(([name]) => name),
    parameterTexts: { ukr: values.map(([, uk]) => uk), rus: values.map(([, uk]) => uk) },
    units: values.map(([, , , unit]) => unit ?? ""),
    qualification: "module",
  },
  dataHex: "00",
  values: values.map(([name, , value, unit]) => ({ name, raw: null, value, unit: unit ?? null, state: null, note: null })),
});
const COUNTS = ["1", "2", "3"].map((n): [string, string, string] => [`Misfire summary  -  Cylinder ${n}`, `Пропуски запалювання — Циліндр ${n}`, n === "2" ? "7" : "0"]);
const ANSWERS = [
  answer("0x0B01", [["Pump duty", "Насос — Робочий цикл", "36", "pct"]]),
  answer("0x0B02", COUNTS),
  // The list has the same under the same words.
  answer("0x0B03", [["Rail pressure of another", "Тиск у рампі", "180", "kPa"]]),
];
const LISTS: LiveLists = {
  modules: [
    {
      ecuFamily: "PCM",
      identifiers: [{ identifier: "0x0A01", parameters: ["Rail pressure"], units: ["kPa"], qualification: "vehicle", parameterTexts: { ukr: ["Тиск у рампі"] } }],
      codes: [],
      beyond: 44,
    },
    {
      ecuFamily: "ABS",
      identifiers: [{ identifier: "0x0A09", parameters: ["Brake pressure"], units: ["kPa"], qualification: "vehicle", parameterTexts: { ukr: ["Тиск гальм"] } }],
      codes: [],
      beyond: 0,
    },
  ],
};

async function live(car: Fake): Promise<void> {
  render(<App session={new CarSession(car.core, QUICK)} />);
  await screen.findByText(/прочитано \d+/);
  fireEvent.click(key(/^Поточні дані/));
  await screen.findByRole("button", { name: "Що ще знає блок?" });
}
const asked = (car: Fake) => car.asked.filter((one) => one.startsWith("beyond"));
const offered = () => [...document.querySelectorAll(".lvlist > .lvgroup, .lvlist > .lvopt")].map((one) => (one.matches(".lvgroup") ? `[${one.textContent}]` : one.textContent));

beforeEach(() => {
  window.localStorage.clear();
  act(() => setLanguage("uk"));
});

describe("what a block knows beyond its list (ADR-0064)", () => {
  it("is asked at a press, once, while the readings go on, and is offered with what the block said", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", liveLists: () => LISTS, beyond: beyond({ state: "RUNNING", asked: 12 }) });
    await live(car);
    expect(asked(car)).toEqual([]);
    fireEvent.click(key("Що ще знає блок?"));
    await waitFor(() => expect(quarter().getByRole("progressbar")).toHaveTextContent("Питаю блок: 12 з 44"));
    expect(quarter().getByText("Показники тим часом ідуть далі.")).toBeVisible();

    car.set({ beyond: beyond({ answers: ANSWERS, refused: 39, notNow: 2 }) });
    // Three and more of one thing stand under its name, and what the list has is not said twice.
    await screen.findByRole("button", { name: "Блок знає ще 4" });
    expect(quarter().getByText("Блок відповів о 10:42.")).toBeVisible();
    expect(quarter().getByText(/^На 2 запитання зараз не відповів: запитайте ще раз/)).toBeVisible();
    expect(offered()).toEqual(["Насос — Робочий цикл36 %", "[Пропуски запалювання]", "Циліндр 10", "Циліндр 27", "Циліндр 30"]);

    for (const name of [/^Циліндр 1/, /^Циліндр 2/, /^Циліндр 3/]) fireEvent.click(quarter().getByRole("checkbox", { name }));
    await waitFor(() => expect(car.asked.at(-1)).toMatch(/^live .*PCM 0x0B02$/));
    const rows = within(screen.getByRole("table")).getAllByRole("row").slice(-4);
    expect(rows.map((row) => row.children[0].textContent)).toEqual(["Пропуски запалювання", "Циліндр 1", "Циліндр 2", "Циліндр 3"]);

    fireEvent.change(screen.getByRole("searchbox"), { target: { value: "насос" } });
    expect(offered()).toEqual(["Насос — Робочий цикл36 %"]);
    fireEvent.change(screen.getByRole("searchbox"), { target: { value: "" } });

    // The list and back: nothing is asked again until the person says so.
    fireEvent.click(key("Перелік"));
    expect(quarter().getByRole("checkbox", { name: /^Тиск у рампі/ })).toBeVisible();
    expect(quarter().queryByRole("button", { name: "Запитати ще раз" })).toBeNull();
    fireEvent.click(key("Блок знає ще 4"));
    expect(asked(car)).toEqual(["beyond PCM"]);
    fireEvent.click(key("Запитати ще раз"));
    await waitFor(() => expect(asked(car)).toEqual(["beyond PCM", "beyond PCM"]));
  });

  it("is not asked for where the data have no more of it, and that is said at once", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", liveLists: () => LISTS });
    await live(car);
    fireEvent.change(quarter().getByRole("combobox"), { target: { value: "ABS" } });
    fireEvent.click(key("Що ще знає блок?"));
    expect(quarter().getByText(/^Більше питати нічого/)).toBeVisible();
    expect(quarter().queryByRole("button", { name: "Запитати ще раз" })).toBeNull();
    expect(asked(car)).toEqual([]);
  });

  it("is broken off with the cable, and what was answered stays", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", liveLists: () => LISTS, beyond: beyond({ state: "RUNNING", asked: 12, answers: ANSWERS.slice(0, 1) }) });
    await live(car);
    fireEvent.click(key("Що ще знає блок?"));
    await waitFor(() => expect(quarter().getByRole("progressbar")).toHaveTextContent("12 з 44"));
    car.set({ cable: "NO_ADAPTER" });
    await screen.findByRole("button", { name: "Блок знає ще 1" });
    expect(quarter().getByText(/^Перервано: запитано 12 з 44\./)).toBeVisible();
    expect(quarter().queryByRole("button", { name: "Запитати ще раз" })).toBeNull();
  });
});
