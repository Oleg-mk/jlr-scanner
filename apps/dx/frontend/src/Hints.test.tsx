import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";
import { App } from "./App";
import { CarSession, type Pace } from "./session";
import { fake } from "./test/fake";
import { setLanguage } from "./words";

const QUICK: Pace = { watch: 5, follow: 1, askAgain: 5, askFor: 20, volts: 5, restart: 1 };
const key = (name: string | RegExp) => screen.getByRole("button", { name });
const SOURCES = Object.entries(import.meta.glob<string>(["./*.tsx", "!./*.test.tsx"], { query: "?raw", import: "default", eager: true }));

beforeEach(() => {
  window.localStorage.clear();
  act(() => setLanguage("uk"));
});

describe("a hint over what has no words (the owner's «додай, підказки» of 2027-01-01)", () => {
  it("comes with every key that has a sign on it alone: no page draws such a key by itself", () => {
    const itself = /<button\b(?:(?!<\/button>)[\s\S])*>\s*(?:[×‹›]|<[A-Z]\w*\s*\/>)\s*<\/button>/;
    expect(SOURCES.length).toBeGreaterThan(25);
    expect(SOURCES.filter(([, source]) => itself.test(source)).map(([name]) => name)).toEqual([]);
  });

  it("is what the key does, and the name of a block that stands by its letters alone", async () => {
    render(<App session={new CarSession(fake({ cable: "ADAPTER_DETECTED" }).core, QUICK)} />);
    await screen.findByText(/прочитано \d+/);
    fireEvent.click(key(/^Поточні дані/));
    const cross = await screen.findByRole("button", { name: "Прибрати: Частота обертання двигуна" });
    expect(cross).toHaveAttribute("title", "Прибрати: Частота обертання двигуна");
    expect(within(cross.closest("tr") as HTMLElement).getByText("PCM")).toHaveAttribute("title", "PCM — Двигун");

    fireEvent.click(key("Акумулятор"));
    const sources = await screen.findAllByText("PCM");
    expect(sources.map((one) => one.title)).toEqual(sources.map(() => "PCM — Двигун"));

    fireEvent.click(key("Історія сесій"));
    fireEvent.click((await screen.findAllByRole("button", { name: "Деталі" }))[0]);
    await waitFor(() => expect(screen.getByText(/^PCM · P0171-00/).closest("li")).toHaveAttribute("title", "PCM — Двигун"));
    expect(key("Зняти вибір сесії")).toHaveAttribute("title", "Зняти вибір сесії");
  });
});
