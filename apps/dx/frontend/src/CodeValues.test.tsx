import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";
import { App } from "./App";
import type { FaultCausesRequest, LiveLists, LiveListsRequest } from "./contracts.generated";
import { atOnce, roomFor, sectionsOf } from "./liveView";
import { CarSession, type Pace } from "./session";
import { code, DISCOVERY, fake, line, named, read, VIN, type Fake } from "./test/fake";
import { setLanguage } from "./words";

const QUICK: Pace = { watch: 5, follow: 1, askAgain: 5, askFor: 20, volts: 5, restart: 1 };
const key = (name: string | RegExp) => screen.getByRole("button", { name });

// Made up here, as every name of them. The engine's block has a value SDD's live list alone knows, and a code that leads to it.
const INPUTS = ["Apply", "Release", "Hold"].map((name) => `Switch inputs  -  ${name}`);
const LISTS: LiveLists = {
  modules: [
    {
      ecuFamily: "PCM",
      identifiers: [
        { identifier: "0x0A01", parameters: ["Rail pressure"], units: ["kPa"], qualification: "vehicle", parameterTexts: { ukr: ["Тиск у рампі"], rus: ["Давление в рампе"] } },
        {
          identifier: "0x0A02",
          parameters: INPUTS,
          units: ["", "", ""],
          qualification: "vehicle",
          parameterTexts: { ukr: ["Входи вимикача — затягування", "Входи вимикача — відпускання", "Входи вимикача — утримання"] },
        },
      ],
      codes: [
        {
          code: "P0087",
          values: [
            { ecuFamily: "PCM", identifier: "0x0A01", parameter: "Rail pressure", isMeasured: true },
            ...INPUTS.map((parameter) => ({ ecuFamily: "PCM", identifier: "0x0A02", parameter, isMeasured: false })),
            // Of a block that kept silent: there is nothing to look at.
            { ecuFamily: "TCM", identifier: "0x0A03", parameter: "Oil temperature", isMeasured: true },
          ],
        },
      ],
      beyond: 0,
    },
  ],
};
const checked = {
  cable: "ADAPTER_DETECTED" as const,
  answers: { PCM: read("PCM", { dtcs: [code("P0087-00", "2F"), code("P0500-00", "08")] }) },
  liveLists: () => LISTS,
};

async function read_(car: Fake): Promise<void> {
  render(<App session={new CarSession(car.core, QUICK)} />);
  await screen.findByText(/прочитано \d+/);
}
const rows = () =>
  within(screen.getByRole("table"))
    .getAllByRole("row")
    .slice(1)
    .map((row) => (row.classList.contains("grp") ? `[${row.textContent}]` : `${row.children[0].textContent}: ${row.children[2].textContent}`));

beforeEach(() => {
  window.localStorage.clear();
  act(() => setLanguage("uk"));
});

describe("the live values that go with a code (ADR-0061)", () => {
  it("are named beside the opened code, and one key leads to them, read at once, and back to the code", async () => {
    const car = fake(checked);
    await read_(car);
    fireEvent.click(key(/^Несправності/));
    fireEvent.click(await screen.findByRole("button", { name: /P0087-00 in English/ }));
    const box = document.querySelector(".lvlook") as HTMLElement;
    expect(within(box).getAllByRole("listitem").map((one) => one.textContent)).toEqual([
      "Тиск у рампікПа",
      "Входи вимикача — затягування",
      "Входи вимикача — відпускання",
      "Входи вимикача — утримання",
    ]);
    // Neither words nor values: that code is not opened.
    expect(screen.queryByRole("button", { name: /P0500-00 in English/ })).toBeNull();
    fireEvent.click(within(box).getByRole("button", { name: "Дивитися наживо" }));

    // The code's own first, then the engine's speed and the car's; what is in one answer is asked for once.
    await waitFor(() => expect(car.asked).toContain("live PCM 0x0A01, PCM 0x0A02, PCM 0xF40C, PCM 0xF40D"));
    expect(screen.getByRole("heading", { name: "Параметри до коду P0087-00" })).toBeVisible();
    await waitFor(() => expect(rows()[0]).toMatch(/^Тиск у рампі: 18\d,\d кПа$/));
    expect(rows().slice(1).map((row) => row.replace(/\d[\d ]*/, "N "))).toEqual([
      "Частота обертання двигуна: N об/хв",
      "Швидкість автомобіля: N км/год",
      "[Входи вимикача]",
      "Затягування: так",
      "Відпускання: ні",
      "Утримання: ні",
    ]);
    const tiles = [...document.querySelectorAll(".lvcodes .lvtile .eyebrow")].map((one) => one.textContent);
    expect(tiles).toEqual(["Тиск у рампі"]);
    expect(document.querySelector(".cluster")).toBeNull();

    fireEvent.click(key("← Повернутися до несправностей"));
    expect(screen.getByRole("button", { name: /P0087-00 in English/ })).toHaveAttribute("aria-expanded", "true");
  });

  it("give way to other parameters while there is room, and to the usual ones when the code is put away", async () => {
    const car = fake(checked);
    await read_(car);
    fireEvent.click(key(/^Несправності/));
    fireEvent.click(await screen.findByRole("button", { name: /P0087-00 in English/ }));
    fireEvent.click(await screen.findByRole("button", { name: "Дивитися наживо" }));
    fireEvent.click(await screen.findByRole("button", { name: "Додати інші параметри" }));
    expect(screen.getByText("Можна додати ще 12")).toBeVisible();
    fireEvent.change(screen.getByRole("searchbox"), { target: { value: "coolant" } });
    fireEvent.click(screen.getByRole("checkbox", { name: /Engine coolant temperature/ }));
    await waitFor(() => expect(car.asked).toContain("live PCM 0x0A01, PCM 0x0A02, PCM 0xF40C, PCM 0xF40D, PCM 0xF405"));
    expect(screen.getByText("Можна додати ще 11")).toBeVisible();
    fireEvent.click(key("← Повернутися до коду"));
    fireEvent.click(key("Прибрати код P0087-00"));
    expect(screen.getByRole("heading", { name: "Параметри" })).toBeVisible();
    await waitFor(() => expect(car.asked).toContain("live PCM 0xF40C, PCM 0xF40D, PCM 0xF405, PCM 0xF404"));
    expect(document.querySelector(".cluster")).not.toBeNull();
  });

  it("are the chosen engine's, and the code's causes with them, when another engine is chosen after they were read", async () => {
    const identity = named(VIN, { ...DISCOVERY, powertrain: null });
    const car = fake({
      ...checked,
      identity: () => ({ ...identity, decoded: { ...identity.decoded!, attributes: [], suggestedPowertrain: null } }),
      liveLists: ({ context }: LiveListsRequest) => (context.powertrain === "V8NA" ? LISTS : { modules: [] }),
      faultCauses: ({ context, codes }: FaultCausesRequest) => ({ codes: codes.map(() => [line(`Причина ${context.powertrain}`, "Cause", "Причина")]) }),
    });
    render(<App session={new CarSession(car.core, QUICK)} />);
    fireEvent.click(await screen.findByRole("button", { name: /^5,0 л · V8/ }));
    await screen.findByText(/прочитано \d+/);
    fireEvent.click(key(/^Несправності/));
    fireEvent.click(await screen.findByRole("button", { name: /P0087-00 in English/ }));
    await waitFor(() => expect(document.querySelector(".explain")).toHaveTextContent("Причина V8NA"));
    await waitFor(() => expect(document.querySelector(".lvlook")).not.toBeNull());

    fireEvent.click(key("Огляд"));
    fireEvent.click(key(/^Двигун 5,0 л/));
    fireEvent.click(key(/^3,0 л · V6 · дизель/));
    await screen.findByText(/прочитано \d+/);
    fireEvent.click(key(/^Несправності/));
    if (document.querySelector(".explain") === null) fireEvent.click(await screen.findByRole("button", { name: /P0087-00 in English/ }));
    await waitFor(() => expect(document.querySelector(".explain")).toHaveTextContent("Причина V6DIESEL"));
    expect(document.querySelector(".lvlook")).toBeNull();
  });
});

describe("the rows of a code's values", () => {
  const states = (...titles: string[]) => sectionsOf(titles, new Set(titles), Object.fromEntries(titles.map((title) => [title, title])));
  const said = (sections: ReturnType<typeof states>) => sections.map(({ title, rows: under }) => [title, ...under.map(({ name }) => name)]);

  it("stand under what they are states of, and a number goes only where nothing is lost with it", () => {
    expect(said(states("Режим 1 — живлення", "Режим 2 — швидкість", "Режим 3 — привід", "Двері — відчинено"))).toEqual([
      [null, "Двері — відчинено"],
      ["Режим", "Живлення", "Швидкість", "Привід"],
    ]);
    expect(said(states("Циліндр 1 — пропуск", "Циліндр 2 — пропуск", "Циліндр 3 — пропуск"))).toEqual([
      [null, "Циліндр 1 — пропуск", "Циліндр 2 — пропуск", "Циліндр 3 — пропуск"],
    ]);
  });

  it("are as many as sixteen identifiers hold, whatever number of parameters stands in each", () => {
    const many = Array.from({ length: 18 }, (_, at) => [`RLM|0x${at}|a`, `RLM|0x${at}|b`]).flat();
    const set = atOnce(many);
    expect(set).toHaveLength(32);
    const fits = roomFor({ set, subject: { of: { block: "RLM", code: "U2007-00" }, usual: { set: [], tiles: [], chart: [] } } });
    expect([fits("RLM|0x3|c"), fits("RLM|0x17|a")]).toEqual([true, false]);
  });
});
