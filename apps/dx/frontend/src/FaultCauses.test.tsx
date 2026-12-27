import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";
import { App } from "./App";
import type { FaultCausesRequest, ProcedureWording } from "./contracts.generated";
import { CarSession, type Pace } from "./session";
import { advice, causes, code, complaint, fake, line, read, type Fake } from "./test/fake";
import { setLanguage } from "./words";

const QUICK: Pace = { watch: 5, follow: 1, askAgain: 5, askFor: 20, volts: 5, restart: 1 };
const key = (name: string | RegExp) => screen.getByRole("button", { name });

// Made up here, as every name of them.
const WIRE = line("Датчик наддуву: обрив", "Boost sensor circuit – open", "Датчик наддува: обрыв");
const LEAK = line("Витік наддувного повітря", "Charge air leak", "Утечка наддувочного воздуха");
const PARTS = [1, 2, 3, 4, 5, 6].map((no) => line(`Деталь ${no}`, `Part ${no}`, `Узел ${no}`));
const TOLD: Record<string, ProcedureWording[]> = { "PCM P0235-94": [WIRE, LEAK], "PCM P0401-00": PARTS };
const checked = {
  cable: "ADAPTER_DETECTED" as const,
  answers: { PCM: read("PCM", { dtcs: [code("P0235-94", "2F"), code("P0401-00", "08"), code("P0500-00", "08")] }) },
  faultCauses: ({ codes }: FaultCausesRequest) => ({ codes: codes.map((one) => TOLD[`${one.ecuFamily} ${one.code}`] ?? []) }),
};

async function read_(car: Fake): Promise<void> {
  render(<App session={new CarSession(car.core, QUICK)} />);
  await screen.findByText(/прочитано \d+/);
}

beforeEach(() => {
  window.localStorage.clear();
  act(() => setLanguage("uk"));
});

describe("what may be wrong where a block keeps a code (ADR-0054)", () => {
  it("stands in the code's own details, in the window's language", async () => {
    const car = fake(checked);
    await read_(car);
    fireEvent.click(key(/^Несправності/));
    fireEvent.click(await screen.findByRole("button", { name: /P0235-94 in English/ }));
    const details = document.querySelector(".explain") as HTMLElement;
    expect(within(details).getByRole("heading", { name: "Можливі причини" })).toBeVisible();
    const said = () => within(details).getAllByRole("listitem").map((one) => one.textContent);
    expect(said()).toEqual(["Датчик наддуву: обрив", "Витік наддувного повітря"]);
    // A code the data has no word of is not opened: there is nothing more to read.
    expect(screen.queryByRole("button", { name: /P0500-00 in English/ })).toBeNull();
    // They are asked for once, for all the codes of the car together, and the car itself is asked nothing.
    expect(car.asked.filter((what) => what.startsWith("possible"))).toEqual(["possible causes of P0235-94,P0401-00,P0500-00"]);
    fireEvent.click(key("Мова: Українська"));
    fireEvent.click(key("Русский"));
    expect(said()).toEqual(["Датчик наддува: обрыв", "Утечка наддувочного воздуха"]);
  });

  it("stands under an advice that ends with the code, the first of them where there are many", async () => {
    const car = fake({
      ...checked,
      complaints: ({ codes }) => ({
        groups: [{ title: line("Двигун", "Engine", "Двигатель"), complaints: [complaint("1", line("Не тягне", "No power", "Не тянет"), codes.map((_, at) => at))] }],
      }),
      causes: () => causes([advice("CODE", "FIRST", { codes: [0] }), advice("CODE", "FIRST", { codes: [1] })], { codes: [0, 1] }),
    });
    await read_(car);
    fireEvent.click(key("Пошук причини"));
    fireEvent.click(await screen.findByRole("checkbox", { name: "Не тягне" }));
    const rows = () => [...document.querySelectorAll(".causes > li")] as HTMLElement[];
    await waitFor(() => expect(rows()).toHaveLength(2));
    const said = (row: HTMLElement) => [...row.querySelectorAll(".causelist li")].map((one) => one.textContent);
    expect(said(rows()[0])).toEqual(["Датчик наддуву: обрив", "Витік наддувного повітря"]);
    expect(said(rows()[1])).toEqual(["Деталь 1", "Деталь 2", "Деталь 3", "Ще 3 — у деталях коду"]);
    // The rest of them are one key away.
    fireEvent.click(within(rows()[1]).getByRole("button", { name: "Деталі" }));
    const details = document.querySelector(".explain") as HTMLElement;
    expect(within(details).getAllByRole("listitem")).toHaveLength(6);
  });
});
