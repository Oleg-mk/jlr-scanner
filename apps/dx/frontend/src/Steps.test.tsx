import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";
import { App } from "./App";
import { PAGES, type PageId } from "./pages";
import { CarSession, type Pace } from "./session";
import { stepsTo } from "./steps";
import { BLOCKS, CODE, DISCOVERY, fake, named, silent, sky, VIN, type Fake } from "./test/fake";
import { setLanguage } from "./words";

/**
 * No page opens empty, and nobody goes on without the engine (2026-12-27, the owner: «простий користувач … одразу тисне
 * поточні дані і отримує пустий екран, нема підказок»; «без вибору двигуна ми не повинні давати йти далі користувачеві,
 * тобто любий клік - вспливає підказка що потрібно зробити»).
 */
const QUICK: Pace = { watch: 5, follow: 1, askAgain: 5, askFor: 20, volts: 5, restart: 1 };
let session: CarSession;
const open = (car: Fake, server = sky()) => {
  session = new CarSession(car.core, QUICK, server.cloud);
  render(<App session={session} />);
};
const key = (name: string | RegExp) => screen.getByRole("button", { name });
const menu = (id: PageId) => [...document.querySelectorAll<HTMLElement>(".nav button")][PAGES.findIndex((page) => page.id === id)];
const title = () => document.querySelector(".head h2")?.textContent;
const hint = () => screen.findByRole("dialog", { name: "Спершу зробіть це" });
/** The steps as they stand: "✓ Кабель під’єднано", "> Увімкніть запалювання", "3 Виберіть двигун…". */
const steps = (within: HTMLElement) =>
  [...within.querySelectorAll(".steplist > li")].map(
    (row) => `${row.className === "done" ? "✓" : row.className === "now" ? ">" : (row.querySelector(".stepmark")?.textContent ?? "")} ${row.querySelector("b")?.textContent ?? ""}`,
  );
/** A car whose number says nothing of its engine: the year had four. */
const unnamed = (more: Parameters<typeof fake>[0] = {}) => {
  const identity = named(VIN, { ...DISCOVERY, powertrain: null });
  return fake({ identity: () => ({ ...identity, decoded: { ...identity.decoded!, attributes: [], suggestedPowertrain: null } }), ...more });
};
const DIESEL = /^3,0 л · V6 · дизель/;

beforeEach(() => {
  window.localStorage.clear();
  act(() => setLanguage("uk"));
});

describe("a page that has nothing to show yet", () => {
  it("is not gone to: a press on it, on every page, says what is to be done first", async () => {
    open(fake());
    await screen.findByRole("heading", { name: "Під’єднайте кабель" });
    for (const page of PAGES.filter((one) => one.id !== "overview")) {
      expect(menu(page.id)).toHaveClass("closed");
      fireEvent.click(menu(page.id));
      const window = await hint();
      expect(steps(window)[0]).toBe("> Під’єднайте кабель");
      expect(window).toHaveTextContent(`Сторінка «${page.label}» відкриється сама, щойно все буде готово.`);
      expect(title()).toBe("Огляд систем");
      fireEvent.click(within(window).getByRole("button", { name: "Закрити" }));
      expect(screen.queryByRole("dialog")).toBeNull();
    }
    expect(menu("overview")).not.toHaveClass("closed");
  });

  it("leads to the code's field where there are no data, and goes on once they have come", async () => {
    open(fake({ data: "NOT_LOADED" }));
    await screen.findByRole("heading", { name: "Введіть код доступу" });
    fireEvent.click(menu("live"));
    const window = await hint();
    expect(steps(window).slice(0, 2)).toEqual(["> Введіть код доступу", "2 Під’єднайте кабель"]);
    fireEvent.click(within(window).getByRole("button", { name: "До коду доступу →" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    const field = await screen.findByRole("textbox", { name: "Код доступу" });
    await waitFor(() => expect(field).toHaveFocus());
    fireEvent.change(field, { target: { value: CODE } });
    fireEvent.click(key("Завантажити дані"));
    expect(steps(await hint())[0]).toBe("> Під’єднайте кабель");
  });

  it("opens by itself after the last step, and every step is done in the one window", async () => {
    open(unnamed());
    await screen.findByRole("heading", { name: "Під’єднайте кабель" });
    fireEvent.click(menu("live"));
    fireEvent.click(within(await hint()).getByRole("button", { name: "Під’єднати модель" }));
    fireEvent.click(await screen.findByRole("button", { name: "2010–2011 · L319" }));
    // The steps come back by themselves, and nobody is told of a cable while the model is put together.
    expect(steps(screen.getByRole("dialog"))[0]).toBe("> Під’єдную цифрову модель");
    await waitFor(async () =>
      expect(steps(await hint())).toEqual([
        "✓ Цифрову модель під’єднано",
        "> Увімкніть запалювання",
        "3 Виберіть двигун, якщо авто не назве його саме",
        "4 Дочекайтеся перевірки блоків",
      ]),
    );
    fireEvent.click(within(await hint()).getByRole("button", { name: "Увімкнути запалювання" }));
    await waitFor(async () => expect(steps(await hint()).slice(1)).toEqual(["✓ Запалювання ввімкнено", "> Виберіть двигун", "4 Дочекайтеся перевірки блоків"]));
    fireEvent.click(within(await hint()).getByRole("button", { name: DIESEL }));
    await waitFor(() => expect(title()).toBe("Поточні параметри"));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(document.querySelectorAll(".nav button.closed")).toHaveLength(0);
  });

  it("does not ask for the model's ignition once it is on: it says what is being read", async () => {
    const car = unnamed();
    const identify = car.core.identify;
    let answer = () => {};
    car.core.identify = async () => {
      await new Promise<void>((over) => (answer = over));
      return identify();
    };
    open(car);
    fireEvent.click(await screen.findByRole("button", { name: /Під’єднати модель/ }));
    fireEvent.click(await screen.findByRole("button", { name: "2010–2011 · L319" }));
    fireEvent.click(menu("live"));
    await waitFor(async () => expect(steps(await hint())[1]).toBe("> Увімкніть запалювання"));
    fireEvent.click(within(await hint()).getByRole("button", { name: "Увімкнути запалювання" }));
    await waitFor(async () => expect(steps(await hint())[1]).toBe("> Запалювання ввімкнено"));
    expect(document.querySelector(".hero h3")).toHaveTextContent("Запалювання ввімкнено");
    expect(screen.queryByText(/Увімкніть запалювання/)).toBeNull();
    await act(async () => answer());
    await waitFor(async () => expect(steps(await hint())).toContain("> Виберіть двигун"));
  });

  it("has the steps in its place where it was open and its car went", async () => {
    open(fake());
    fireEvent.click(await screen.findByRole("button", { name: /Під’єднати модель/ }));
    fireEvent.click(await screen.findByRole("button", { name: "2010–2011 · L319" }));
    await waitFor(() => expect(session.getState()).toMatchObject({ connected: true, stage: 1 }));
    await act(() => session.switchIgnition(true));
    fireEvent.click(menu("configuration"));
    expect(title()).toBe("Конфігурація і програми блоків");
    await act(() => session.switchIgnition(false));
    expect(title()).toBe("Конфігурація і програми блоків");
    expect(steps(document.querySelector<HTMLElement>(".panel.closed")!)[1]).toBe("> Увімкніть запалювання");
  });

  it("says what its steps are in every state the window can be in", () => {
    const now = (state: Partial<ReturnType<CarSession["getState"]>>) => {
      const whole = { ...new CarSession(fake().core, QUICK).getState(), data: { state: "ready" as const, message: null }, ...state };
      return PAGES.map(({ id }) => stepsTo(id, whole)?.find((step) => step.state === "now")?.id ?? "open");
    };
    const all = (step: string) => ["open", ...PAGES.slice(1).map(() => step)];
    open(fake());
    expect(now({ data: { state: "absent", message: null } })).toEqual(all("data"));
    expect(now({})).toEqual(all("cable"));
    // The cable is in the computer and in no car.
    expect(now({ connected: true, supply: "none", stage: 1 })).toEqual(all("cable"));
    expect(now({ connected: true, supply: "battery", stage: 1 })).toEqual(all("ignition"));
  });
});

describe("the engine", () => {
  it("is asked for before anything is read, and until it is chosen no page opens", async () => {
    const car = unnamed({ cable: "ADAPTER_DETECTED" });
    open(car);
    // The list stands open by itself, on the page's one gold key; there is no row that says the engine is not known.
    const list = await screen.findByRole("group", { name: "Оберіть двигун" });
    const rows = within(list).getAllByRole("button").map((row) => row.textContent);
    expect(rows.slice(1)).toEqual(["4,0 л · V6 · бензин · атмосферний", "5,0 л · V8 · бензин · атмосферний", "2,7 л · V6 · дизель · турбо", "3,0 л · V6 · дизель · турбо"]);
    expect(document.querySelector(".engbtn")).toHaveClass("awaited");
    expect(screen.getByText(/Перевірка почнеться, щойно ви виберете двигун/)).toBeVisible();
    // Nothing was asked, and no nought says that something was.
    expect([...document.querySelectorAll(".stat strong")].map((figure) => figure.textContent)).toEqual(["—", "—", "—", "—"]);
    expect(document.querySelector(".strips")).toBeNull();
    expect(car.asked.filter((what) => /^(configuration|codes|mileage|battery|records)/.test(what))).toEqual([]);
    for (const page of PAGES.filter((one) => one.id !== "overview")) {
      fireEvent.click(menu(page.id));
      expect(steps(await hint())).toContain("> Виберіть двигун");
      expect(title()).toBe("Огляд систем");
      fireEvent.keyDown(document, { key: "Escape" });
    }
    fireEvent.click(within(list).getByRole("button", { name: DIESEL }));
    await screen.findByText(/прочитано \d+/);
    expect(car.asked.filter((what) => what.startsWith("survey")).at(-1)).toBe("survey L319 MY10 V6DIESEL 3L");
    expect(car.asked.filter((what) => what.startsWith("codes"))).toEqual(["codes ABS", "codes PCM", "codes RLM"]);
    expect(document.querySelectorAll(".nav button.closed")).toHaveLength(0);
  });

  it("once chosen, is taken at once; and while the car's blocks are looked up the steps say to wait, and no nought is said", async () => {
    let found = () => {};
    const look = new Promise<void>((over) => (found = over));
    const car = unnamed({ cable: "ADAPTER_DETECTED" });
    const survey = car.core.survey;
    car.core.survey = async (context) => {
      await look;
      return survey(context);
    };
    const figures = () => [...document.querySelectorAll(".stat strong")].map((figure) => figure.textContent);
    open(car);
    await screen.findByRole("button", { name: DIESEL });
    expect(document.querySelector(".top .sub")).toHaveTextContent(/L319 · двигун ще не вибрано$/);
    expect(figures()).toEqual(["—", "—", "—", "—"]);
    fireEvent.click(menu("network"));
    fireEvent.click(within(await hint()).getByRole("button", { name: DIESEL }));
    // On his Mac and on the walk of 2026-12-27 a press on an engine was answered after five seconds: it looked as if it had not worked.
    const said = ["✓ Кабель під’єднано", "✓ Запалювання ввімкнено", "✓ Двигун: 3,0 л · V6 · дизель · турбо", "> Зачекайте, іде перевірка блоків"];
    await waitFor(async () => expect(steps(await hint())).toEqual(said));
    expect(document.querySelector(".top .sub")).toHaveTextContent(/L319$/);
    expect(figures()).toEqual(["—", "—", "—", "—"]);
    // No page of the car's blocks opens before there are any to show.
    expect(menu("network")).toHaveClass("closed");
    await act(async () => found());
    await waitFor(() => expect(title()).toBe("Мережа автомобіля"));
  });

  it("that did not answer is said on the live page, and not left to be missed", async () => {
    // Another block has values of its own to choose from.
    const values = BLOCKS.find((one) => one.ecuFamily === "PCM")!.readableIdentifiers;
    open(fake({ cable: "ADAPTER_DETECTED", answers: { PCM: silent("PCM") }, blocks: BLOCKS.map((one) => (one.ecuFamily === "ABS" ? { ...one, readableIdentifiers: values } : one)) }));
    await screen.findByText(/прочитано \d+/);
    fireEvent.click(menu("live"));
    expect(await screen.findByText(/Блок двигуна не відповів, тому його обертів, швидкості й температури тут немає/)).toBeVisible();
  });
});

describe("the code from our letter", () => {
  it("typed on the overview opens the way to the pages", async () => {
    const [car, server] = [fake({ data: "NOT_LOADED", copy: [] }), sky()];
    open(car, server);
    fireEvent.change(await screen.findByRole("textbox", { name: "Код доступу" }), { target: { value: CODE } });
    fireEvent.click(key("Завантажити дані"));
    await screen.findByRole("heading", { name: "Під’єднайте кабель" });
    fireEvent.click(menu("live"));
    expect(steps(await hint())[0]).toBe("> Під’єднайте кабель");
  });
});
