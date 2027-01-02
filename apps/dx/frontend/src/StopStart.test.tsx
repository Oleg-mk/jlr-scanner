import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";
import { App } from "./App";
import type { KeptSession, StopStartHindrance, StopStartSnapshot } from "./contracts.generated";
import { PAGES, type PageId } from "./pages";
import { CarSession, type Pace } from "./session";
import { orderOf, rowOfLine, rowOfReading, tilesOf } from "./stopStartView";
import { condition, fake, FREE, lamp, line, trial, type Fake } from "./test/fake";
import { setLanguage } from "./words";

/** «Стоп-старт» (ADR-0055; the owner's «Так, будуємо» of 2026-12-27): SDD's check of the engine's own stops and starts. */
const QUICK: Pace = { watch: 5, follow: 1, askAgain: 5, askFor: 20, volts: 5, restart: 1 };
let session: CarSession;
/** A car on the cable, checked. */
const checked = async (more: Parameters<typeof fake>[0] = {}): Promise<Fake> => {
  const car = fake({ cable: "ADAPTER_DETECTED", ...more });
  session = new CarSession(car.core, QUICK);
  render(<App session={session} />);
  await screen.findByText(/прочитано \d+/);
  return car;
};
const key = (name: string | RegExp) => screen.getByRole("button", { name });
const menu = (id: PageId) => [...document.querySelectorAll<HTMLElement>(".nav button")][PAGES.findIndex((page) => page.id === id)];
const title = () => document.querySelector(".head h2")?.textContent;
/** The four steps as they stand: "> 1 · На місці | готово | ніщо не заважає", the one under way marked. */
const tiles = () =>
  [...document.querySelectorAll(".stats.steady > .stat")].map(
    (one) => `${one.getAttribute("aria-current") === "step" ? "> " : ""}${["div", "strong", "small"].map((part) => one.querySelector(part)?.textContent).join(" | ")}`.replaceAll("\u00a0", " "),
  );
const order = () => document.querySelector<HTMLElement>(".spdo")!;
const said = () => within(order()).getByRole("status");
const CHARGE: StopStartHindrance = {
  names: [line("Живлення", "Power supply", "Питание"), line("Заряд батареї", "Battery charge", "Заряд батареи")],
  reasons: [line("малий заряд батареї", "low battery charge", "малый заряд батареи")],
  says: line("Так буває після коротких поїздок.", "It happens after short trips.", "Так бывает после коротких поездок."),
  steps: [line("Поїздіть годину.", "Drive for an hour.", "Поездите час.")],
  page: "BATTERY",
};
/** The same car with its charge in the way. */
const held = (more: Partial<StopStartSnapshot> = {}): StopStartSnapshot =>
  trial({
    readings: trial().readings.map((one) => (one.id === "16" ? { ...one, value: 57, mark: "BAD" } : one)),
    lines: trial().lines.map((one) => (one.id === "supply" ? { ...one, says: CHARGE.reasons, mark: "BAD" } : one)),
    hindrances: [CHARGE],
    inTheWay: 2,
    ...more,
  });
const speed = (kph: number) => trial().readings.map((one) => (one.id === "6" ? { ...one, value: kph } : one));
const over = (verdict: StopStartSnapshot["verdict"], more: Partial<StopStartSnapshot> = {}): StopStartSnapshot =>
  trial({ state: "FINISHED", stage: "RESTARTING", verdict, topSpeed: 34, stoodMs: null, stoppedAfterMs: 1_200, restedMs: 8_000, ...more });

beforeEach(() => {
  window.localStorage.clear();
  act(() => setLanguage("uk"));
});

describe("«Стоп-старт»", () => {
  it("is closed for a car that has no such check, says so, and no key leads to it", async () => {
    await checked({ stopStartOffer: () => "NO_CHECK" });
    expect(menu("stopstart")).toHaveClass("closed");
    fireEvent.click(menu("stopstart"));
    const window = screen.getByRole("dialog", { name: "Для цього авто перевірки стоп-старту немає" });
    expect(window).toHaveTextContent("Цієї моделі з таким роком і двигуном серед них немає.");
    expect(window.querySelector(".steplist")).toBeNull();
    fireEvent.click(within(window).getByRole("button", { name: "Закрити" }));
    fireEvent.click(menu("battery"));
    expect(screen.queryByRole("button", { name: "Стоп-старт →" })).toBeNull();
  });

  it("does not say it of the car where only the data are older than the check", async () => {
    await checked({ stopStartOffer: () => "NOT_IN_DATA" });
    fireEvent.click(menu("stopstart"));
    expect(screen.getByRole("dialog", { name: "Перевірки стоп-старту в даних ще немає" })).toHaveTextContent(/запустіть ProwlOne DX з інтернетом/);
  });

  it("asks for the gearbox where nothing the car says of itself tells it, and opens by itself after that", async () => {
    const car = await checked({ stopStartOffer: ({ automatic }) => (automatic === null ? "GEARBOX_NOT_STATED" : "READY"), stopStart: trial({ automatic: false }) });
    fireEvent.click(menu("stopstart"));
    const window = screen.getByRole("dialog", { name: "Спершу зробіть це" });
    expect([...window.querySelectorAll(".steplist > li")].map((row) => `${row.className} ${row.querySelector("b")?.textContent}`).slice(-2)).toEqual([
      "done Блоки перевірено",
      "now Виберіть коробку передач",
    ]);
    fireEvent.click(within(window).getByRole("button", { name: "Механічна" }));
    await waitFor(() => expect(title()).toBe("Стоп-старт"));
    await waitFor(() => expect(tiles()[3]).toMatch(/^4 · Натиснути зчеплення/));
    expect(car.requests.trials).toMatchObject([{ automatic: false, context: { vehicleProgram: "L319" } }]);
  });

  it("begins by itself, says what is in the way and what to do, and leads the drive to its end with no press", async () => {
    const car = await checked({ stopStart: trial({ readings: trial().readings.map((one) => (one.id === "4" ? { ...one, value: 0, mark: "BAD" } : one)), inTheWay: 1 }) });
    fireEvent.click(menu("stopstart"));
    // The engine first: nothing else is to be looked at before it runs.
    await waitFor(() => expect(said()).toHaveTextContent("Заведіть двигун"));
    car.set({ stopStart: held() });
    await waitFor(() => expect(tiles()[0]).toBe("> 1 · На місці | заважають 2 | двигун працює, авто стоїть"));
    expect(within(order()).getByRole("heading", { name: "Живлення, заряд батареї" })).toBeVisible();
    expect(order()).toHaveTextContent(/Малий заряд батареї\. Так буває після коротких поїздок\.Поїздіть годину\./);
    expect(within(order()).getByRole("button", { name: "Акумулятор" })).toBeVisible();
    const row = screen.getByText("Заряд батареї", { selector: ".sptable .nm" }).closest("tr")!;
    expect(row).toHaveClass("bad");
    expect(row).toHaveTextContent(/заважає.*57 %.*треба від 59 %/);

    car.set({ stopStart: trial() });
    await waitFor(() => expect(tiles().slice(0, 2)).toEqual(["1 · На місці | готово | ніщо не заважає", "> 2 · Рушити | 0 км/год | розженіться понад 16 км/год"]));
    expect(said()).toHaveTextContent("Рушайте");
    car.set({ stopStart: trial({ stage: "STOPPING", readings: speed(9), topSpeed: 34 }) });
    await waitFor(() => expect(tiles()[2]).toBe("> 3 · Зупинитися | 9 км/год | зупиніться повністю"));
    expect(tiles().slice(0, 2)).toEqual(["1 · На місці | готово | ніщо не заважало", "2 · Рушити | готово | розігналися до 34 км/год"]);
    car.set({ stopStart: trial({ stage: "STOPPING", topSpeed: 34, stoodMs: 4_300 }) });
    await waitFor(() => expect(said()).toHaveTextContent("Тримайте гальмо"));
    expect(tiles()[2]).toBe("> 3 · Зупинитися | стоїть 4 с | двигун має стати за 10 с");
    car.set({ stopStart: trial({ stage: "RESTARTING", topSpeed: 34, stoppedAfterMs: 1_200, restedMs: 8_000 }) });
    await waitFor(() => expect(said()).toHaveTextContent("Відпустіть гальмо"));
    expect(tiles().slice(2)).toEqual(["3 · Зупинитися | готово | двигун зупинився за 1 с", "> 4 · Відпустити гальмо | стоїть 8 с | двигун має завестися сам"]);

    const kept = car.asked.filter((one) => one === "keep").length;
    car.set({ stopStart: over("WORKS") });
    await waitFor(() => expect(said()).toHaveTextContent("Стоп-старт працює"));
    expect(tiles()[3]).toBe("4 · Відпустити гальмо | готово | двигун завівся сам");
    await waitFor(() => expect(car.asked.filter((one) => one === "keep").length).toBeGreaterThan(kept));
    expect(order()).toHaveTextContent("Підсумок збережено в історії сесій.");
    // What it came to stands on the page until it is made again; nobody pressed a key on the way.
    expect(car.asked.filter((one) => one.startsWith("stop-start"))).toEqual(["stop-start"]);
    car.set({ stopStart: trial() });
    fireEvent.click(key("Повторити"));
    await waitFor(() => expect(said()).toHaveTextContent("Рушайте"));
  });

  it("ends when its page is left, comes back to begin anew, and reads no voltage while the engine may stop by itself", async () => {
    const car = await checked({ stopStart: held() });
    const voltage = car.core.voltage;
    let volts = 0;
    car.core.voltage = () => {
      volts += 1;
      return voltage();
    };
    await waitFor(() => expect(volts).toBeGreaterThan(1));
    fireEvent.click(menu("stopstart"));
    await screen.findByRole("heading", { name: "Живлення, заряд батареї" });
    const read = volts;
    await act(() => new Promise((over) => setTimeout(over, 60)));
    expect(volts - read).toBeLessThan(2);
    fireEvent.click(within(order()).getByRole("button", { name: "Акумулятор" }));
    expect(title()).toBe("Акумулятор");
    await waitFor(() => expect(car.asked.filter((one) => one.startsWith("stop-start"))).toEqual(["stop-start", "stop-start stop"]));
    await waitFor(() => expect(volts).toBeGreaterThan(read + 2));
    fireEvent.click(key("← Повернутися до стоп-старту"));
    await waitFor(() => expect(car.asked.filter((one) => one === "stop-start")).toHaveLength(2));
    expect(await screen.findByRole("heading", { name: "Живлення, заряд батареї" })).toBeVisible();
  });

  it("says that the car went silent when its cable is taken out on the way", async () => {
    const car = await checked({ stopStart: trial({ stage: "DRIVING", readings: speed(12) }) });
    fireEvent.click(menu("stopstart"));
    await waitFor(() => expect(tiles()[1]).toBe("> 2 · Рушити | 12 км/год | розженіться понад 16 км/год"));
    car.set({ cable: "NO_ADAPTER" });
    await waitFor(() => expect(said()).toHaveTextContent("Авто не відповідає"));
    expect(key("Повторити")).toBeDisabled();
  });

  it("keeps how a check ended when the one after it is only broken off", async () => {
    const car = await checked({ stopStart: over("WORKS") });
    fireEvent.click(menu("stopstart"));
    await waitFor(() => expect(said()).toHaveTextContent("Стоп-старт працює"));
    car.set({ stopStart: trial() });
    fireEvent.click(key("Повторити"));
    await waitFor(() => expect(said()).toHaveTextContent("Рушайте"));
    fireEvent.click(menu("sessions"));
    fireEvent.click((await screen.findAllByRole("button", { name: /Деталі/ }))[0]);
    expect(document.querySelector(".split > .panel:last-child")).toHaveTextContent("Стоп-стартдвигун зупинився й завівся сам");
  });

  it("is told of in the session's history and in its report, with what was in the way", async () => {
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
      stopStart: { verdict: "NOT_STOPPED", hindrances: [CHARGE] },
      misfire: null,
      gearbox: null,
      gears: null,
      fuelTrim: null,
      adblue: null,
      timingChain: null,
      crashRecords: null,
      alarmMemory: null,
      terrainModes: null,
      mayBeGateway: [],
      writtenBy: null,
    };
    await checked({ history: { kept: true, sessions: [earlier], unreadable: 0 }, stopStart: over("WORKS") });
    fireEvent.click(menu("stopstart"));
    await waitFor(() => expect(said()).toHaveTextContent("Стоп-старт працює"));
    fireEvent.click(menu("sessions"));
    await waitFor(() => expect(screen.getAllByRole("button", { name: /^Деталі/ })).toHaveLength(2));
    const details = screen.getAllByRole("button", { name: /^Деталі/ });
    fireEvent.click(details[0]);
    const facts = () => Object.fromEntries([...document.querySelectorAll(".bfacts dt")].map((dt) => [dt.textContent, dt.nextElementSibling?.textContent]));
    expect(facts()).toMatchObject({ "Стоп-старт": "двигун зупинився й завівся сам", "Що зроблено": expect.stringMatching(/стоп-старт$/) });
    fireEvent.click(details[1]);
    expect(facts()["Стоп-старт"]).toBe("двигун не зупинився сам: живлення, заряд батареї");
    fireEvent.click(key("Відкрити звіт"));
    expect(screen.getByRole("dialog")).toHaveTextContent("Стоп-старт: двигун не зупинився сам: живлення, заряд батареї.");
  });
});

describe("what the page says of each end", () => {
  const big = (seen: StopStartSnapshot) => orderOf(seen, true).big;
  it("names what was in the way, and where the car named nothing, what to try", () => {
    expect(orderOf(over("NOT_STOPPED", { hindrances: [CHARGE] }), true)).toMatchObject({ head: "Причина", big: null, todo: [{ title: "Живлення, заряд батареї", page: "battery" }] });
    expect(orderOf(over("NOT_STOPPED"), true)).toMatchObject({ big: "Двигун не зупинився", todo: [{ steps: ["Повторіть і тисніть на гальмо міцніше.", "Не допомагає? Перегляньте коди несправностей."], page: "faults" }] });
    expect(orderOf(over("NOT_STOPPED", { automatic: false }), true).todo[0].steps[0]).toBe("Повторіть: нейтраль, зчеплення відпущене.");
    expect([big(over("NOT_STARTED")), big(over("IGNITION_OFF")), big(over("ENDED"))]).toEqual(["Двигун не завівся", "Запалювання вимкнули", "Перевірку зупинено"]);
    expect(orderOf("failed", true).big).toBe("Перевірка не почалася");
    // The digital model keeps nothing, and a car that went silent left nothing to keep.
    expect([over("WORKS"), over("NO_ANSWER")].map((seen, at) => orderOf(seen, at === 1).foot)).toEqual([null, null]);
  });

  it("does not call a step done that was not", () => {
    const shown = (seen: StopStartSnapshot) => tilesOf(seen).map((tile) => `${tile.now ? "> " : ""}${tile.figure}`.replaceAll("\u00a0", " "));
    // The check was opened on the way: nothing is known of the car before that.
    expect(shown(trial({ stage: "STOPPING", inTheWay: null, topSpeed: 40, readings: speed(30) }))).toEqual(["—", "готово", "> 30 км/год", "—"]);
    // It drove off with something in the way.
    expect(shown(trial({ stage: "DRIVING", inTheWay: 2, readings: speed(5) }))).toEqual(["заважало 2", "> 5 км/год", "—", "—"]);
    expect(shown(over("NOT_STOPPED", { stage: "STOPPING", stoppedAfterMs: null, restedMs: null, stoodMs: 10_000, inTheWay: 0 }))).toEqual(["готово", "готово", "> двигун не став", "—"]);
    expect(shown(over("NOT_STARTED"))).toEqual(["готово", "готово", "готово", "> не завівся"]);
    expect(shown(over("ENDED", { stage: "STANDING", topSpeed: null, stoppedAfterMs: null, restedMs: null, inTheWay: null }))).toEqual(["—", "—", "—", "—"]);
  });

  it("asks of a charge and a voltage only that there is enough, and says what is known of a silent one", () => {
    const note = (one: ReturnType<typeof condition>) => [rowOfReading(one).note, rowOfReading(one).value].map((said) => said?.replaceAll("\u00a0", " "));
    const volts = condition("12", line("Напруга при пуску", "Voltage at the start", "Напряжение при пуске"), 7.84, "V", 6, 16);
    expect(note(volts)).toEqual(["треба від 6 В", "7,8 В"]);
    expect(note({ ...volts, value: 16.4 })).toEqual(["треба 6–16 В", "16,4 В"]);
    expect(note({ ...volts, value: null, mark: "SILENT" })).toEqual(["не відповідає", "—"]);
    expect(note(condition("4", line("Оберти", "Engine speed", "Обороты"), 690, "rpm", 0, 0, { need: "NOUGHT", mark: "BAD" }))).toEqual(["мало бути 0", "690 об/хв"]);
  });

  it("says the first of a system's reasons in its row and how many more there are, and every one of them where it says what to do", () => {
    const [low, cold] = [line("малий заряд батареї", "low battery charge", "малый заряд батареи"), line("надворі холодно", "too cold outside", "на улице холодно")];
    const row = lamp("supply", false, line("Живлення", "Power supply", "Питание"), low, { mark: "BAD" });
    expect([rowOfLine(row).note, rowOfLine({ ...row, says: [low, cold] }).note]).toEqual(["малий заряд батареї", "малий заряд батареї +1"]);
    expect(orderOf(over("NOT_STOPPED", { hindrances: [{ ...CHARGE, reasons: [low, cold], says: null }] }), true).todo[0].text).toBe("Малий заряд батареї, надворі холодно.");
  });

  it("says it in English and in Russian too", () => {
    act(() => setLanguage("en"));
    expect(tilesOf(held())[0]).toMatchObject({ title: "1 · Standing", figure: "2 in the way" });
    act(() => setLanguage("ru"));
    expect(tilesOf(held())[0]).toMatchObject({ title: "1 · На месте", figure: "мешают 2" });
    expect(lamp("x", true, FREE, FREE).says[0].rus).toBe("не мешает");
  });
});
