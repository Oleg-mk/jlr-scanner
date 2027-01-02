import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";
import { App } from "./App";
import { CarAbove } from "./CarAbove";
import { isTwoSeater } from "./cars";
import type { CrashRecords, CrashRecordSnapshot, KeptSession } from "./contracts.generated";
import { chartOf, endOfCrashes, factsOfCrashes, figuresOfCrashes, firedText, orderOfCrashes, tilesOfCrashes } from "./crashView";
import { PAGES, type PageId } from "./pages";
import { CarSession, type Pace } from "./session";
import { crashed, crashesTold, fake, read, struck, type Fake } from "./test/fake";
import { setLanguage } from "./words";

/** «Аварії», the second view of «Пам’ять авто» (ADR-0060; the owner's «Так, будуємо» of 2026-12-30). */
const QUICK: Pace = { watch: 5, follow: 1, askAgain: 5, askFor: 20, volts: 5, restart: 1 };
let session: CarSession;
const checked = async (more: Parameters<typeof fake>[0] = {}): Promise<Fake> => {
  const car = fake({ cable: "ADAPTER_DETECTED", answers: { PCM: read("PCM", { dtcs: [] }) }, ...more });
  session = new CarSession(car.core, QUICK);
  render(<App session={session} />);
  await screen.findByText(/прочитано \d+/);
  fireEvent.click(menu("mileage"));
  return car;
};
const key = (name: string | RegExp) => screen.getByRole("button", { name });
const menu = (id: PageId) => [...document.querySelectorAll<HTMLElement>(".nav button")][PAGES.findIndex((page) => page.id === id)];
const title = () => document.querySelector(".head h2")?.textContent;
const plain = (text: string | null | undefined) => (text ?? "").replaceAll("\u00a0", " ").replaceAll("\u2060", "");
const said = () => plain(document.querySelector(".spdo")?.textContent);
const views = () => [...document.querySelectorAll(".views button")].map((one) => `${one.textContent}${one.getAttribute("aria-pressed") === "true" ? " *" : ""}`);
const tiles = () => [...document.querySelectorAll(".stats > .stat")].map((one) => plain(["div", "small", "strong"].map((part) => one.querySelector(part)?.textContent).join(" | ")));
const facts = () => [...document.querySelectorAll(".crpanel .gbfacts p")].map((one) => plain([one.firstChild, one.querySelector("small")].map((part) => part?.textContent).join(" | ")));
const fired = () => [...document.querySelectorAll(".crfired li")].map((one) => plain(["b", "span", "em"].map((part) => one.querySelector(part)?.textContent).join(" ")));
const asked = (car: Fake) => car.asked.filter((what) => what === "crashes").length;

const reading = () => crashesTold({ records: ["WAITING", "WAITING"], carNumber: "WAITING", faults: null }, { state: "RUNNING" });
const one = (told: Partial<CrashRecords> = {}) => crashesTold({ records: ["READ", "NOTHING"], crashes: [crashed()], ...told });
/** The newest first, as its block gives them. */
const two = (told: Partial<CrashRecords> = {}) => crashesTold({ records: ["READ", "READ"], crashes: [crashed(), struck()], ...told });

/** What the quarter says, in one line, without a car to ask. */
const told = (seen: CrashRecordSnapshot | "failed" | null) => {
  const { big, text, todo, foot } = orderOfCrashes(seen);
  return plain([big, text, ...todo.map((step) => [step.title, step.text, ...step.steps, step.page && `→ ${step.page}`].filter(Boolean).join(": ")), foot].filter(Boolean).join(" | "));
};

beforeEach(() => {
  window.localStorage.clear();
  act(() => setLanguage("uk"));
});

describe("what the airbags' block remembers of crashes (ADR-0060)", () => {
  it.each([
    ["NO_CHECK", "З цього авто запис про аварії не прочитати", /приблизно з 2010 року/],
    ["NOT_IN_DATA", "Читання записів про аварії в даних ще немає", /старші за програму/],
    ["NOT_KEPT", "Блок подушок не дає запису про аварії", /відповів відмовою/],
  ] as const)("is locked where there is nothing to show, and says why: %s", async (offer, head, words) => {
    const car = await checked({ crashOffer: () => offer });
    expect(title()).toBe("Пам’ять авто");
    expect(views()).toEqual(["Пробіг *", "Аваріїще закрита", "Сигналізація", "Бездоріжжяще закрита"]);
    fireEvent.click(key(/^Аварії/));
    const window = within(screen.getByRole("dialog"));
    expect(window.getByRole("heading")).toHaveTextContent(head);
    expect(window.getByText(words)).toBeVisible();
    fireEvent.click(window.getByRole("button", { name: "Закрити" }));
    // The mileage is open still, and the car was asked nothing.
    expect(views()[0]).toBe("Пробіг *");
    expect(screen.getByRole("heading", { name: "Пробіг у кожному блоці" })).toBeVisible();
    expect(asked(car)).toBe(0);
  });

  it("is read when its view is first opened, and stands until the person asks for it again", async () => {
    const car = await checked({ crashes: reading() });
    expect(asked(car)).toBe(0);
    fireEvent.click(key("Аварії"));
    await waitFor(() => expect(said()).toBe("ПідсумокПовторитиЧитаю пам’ять блока подушокЗапис великий, зачекайте трохи. Запалювання не вимикайте."));
    expect(key("Повторити")).toBeDisabled();
    expect(tiles()).toEqual(["Аварії | зчитую | —", "Удар | зчитую | —", "Перед ударом | зчитую | —", "Коли | зчитую | —"]);
    expect(facts()).toEqual(["Номер авто в блоці подушок | зчитую…", "Коди в блоці подушок | зчитую…"]);
    car.set({ crashes: one() });
    await waitFor(() => expect(said()).toContain("Подушки спрацювали"));
    expect(tiles()).toEqual([
      "Аварії | подушки спрацювали | 1",
      "Удар | спереду ліворуч | 31 км/год",
      "Перед ударом | водій гальмував | 54 км/год",
      "Коли | увімкнень запалювання тому | 412",
    ]);
    expect(said()).toBe(
      "ПідсумокПовторитиПодушки спрацювалиАвто вдарилося спереду ліворуч на швидкості 54 км/год. Останню секунду водій гальмував." +
        "Що перевіритиЧи замінено подушки, паски й сам блок подушок.Кузов спереду ліворуч.Чи гасне лампа подушок після запуску.Звіт",
    );
    expect(plain(screen.getByRole("img", { name: /до удару/ }).getAttribute("aria-label"))).toBe("За 5 с до удару 72 км/год, в мить удару 54 км/год. Останню секунду водій гальмував.");
    expect(plain(document.querySelector(".crafter h4")?.textContent)).toBe("Удар спереду ліворучза 0,12 с швидкість змінилася на 31 км/год");
    expect(fired()).toEqual(["1 Пасок водія 14 мс", "2 Пасок пасажира 14 мс", "3 Подушка водія 18 мс", "4 Колінна подушка 22 мс", "5 Ліва шторка 26 мс"]);
    // As many numbers stand on the car as there are in the list.
    expect([...document.querySelectorAll(".crcar .no text")].map((no) => no.textContent)).toEqual(["1", "2", "3", "4", "5"]);
    expect(document.querySelector(".crbelts")).toHaveTextContent("Пристебнуті: водій і пасажир спереду");
    expect(facts()).toEqual(["Блок подушок від цього авто | номер авто в ньому збігається", "Кодів у блоці подушок немає | "]);
    fireEvent.click(key("Пробіг"));
    expect(screen.getByRole("heading", { name: "Пробіг у кожному блоці" })).toBeVisible();
    fireEvent.click(key("Аварії"));
    fireEvent.click(menu("battery"));
    fireEvent.click(menu("mileage"));
    expect(views()).toEqual(["Пробіг", "Аварії *", "Сигналізація", "Бездоріжжяще закрита"]);
    expect(asked(car)).toBe(1);
    fireEvent.click(key("Повторити"));
    await waitFor(() => expect(asked(car)).toBe(2));
  });

  it("does not take a memory with nothing in it for a car that was never hit", async () => {
    await checked();
    fireEvent.click(key("Аварії"));
    await waitFor(() => expect(said()).toContain("Аварій не записано"));
    expect(tiles()).toEqual(["Аварії | блок подушок не записав жодної | 0", "Удар | не було | —", "Перед ударом | не було | —", "Коли | не було | —"]);
    expect(said()).toContain(
      "Чи можна цьому вірити?Номер авто в блоці збігається. Порожньо буде й після легкого удару, і в новому блоці, поставленому після аварії. Спитайте про ремонт і огляньте кузов.",
    );
    expect(document.querySelector(".crwould h4")).toHaveTextContent("Що записав би блок подушок");
    expect(document.querySelector(".crfired p")).toHaveTextContent("За записом нічого: ні подушки, ні паски.");
    // Nothing of anybody's driving: there is nothing to ask about before the file is saved.
    fireEvent.click(within(document.querySelector<HTMLElement>(".spdo")!).getByRole("button", { name: "Звіт перевірки" }));
    expect(within(screen.getByRole("dialog")).getByRole("button", { name: "Зберегти файл сесії" })).toBeVisible();
    expect(screen.queryByRole("checkbox")).toBeNull();
  });

  it("opens the last of two, and the other one on a press", async () => {
    await checked({ crashes: two() });
    fireEvent.click(key("Аварії"));
    await waitFor(() => expect(said()).toContain("Дві аварії"));
    const choice = within(screen.getByRole("group", { name: "Яку аварію показати" }));
    const keys = () => choice.getAllByRole("button").map((each) => `${plain(each.textContent)}${each.getAttribute("aria-pressed") === "true" ? " *" : ""}`);
    expect(keys()).toEqual(["Ззаду1 206 увімкнень тому", "Спереду ліворуч412 увімкнень тому *"]);
    expect(tiles()[0]).toBe("Аварії | в одній спрацювали подушки | 2");
    expect(tiles()[1]).toBe("Удар | спереду ліворуч | 31 км/год");
    const summary = said();
    fireEvent.click(choice.getAllByRole("button")[0]);
    expect(keys()).toEqual(["Ззаду1 206 увімкнень тому *", "Спереду ліворуч412 увімкнень тому"]);
    expect(tiles().slice(1)).toEqual(["Удар | ззаду | 11 км/год", "Перед ударом | авто стояло | 0 км/год", "Коли | увімкнень запалювання тому | 1 206"]);
    expect(document.querySelector(".crfired p")).toHaveTextContent("Нічого: ні подушки, ні паски.");
    // What the two of them mean together is of neither alone.
    expect(said()).toBe(summary);
  });

  it("goes into the file for us only where the person has ticked it", async () => {
    const car = await checked({ crashes: one(), savedAt: "D:\\session.json" });
    fireEvent.click(key("Аварії"));
    await waitFor(() => expect(said()).toContain("Подушки спрацювали"));
    fireEvent.click(within(document.querySelector<HTMLElement>(".spdo")!).getByRole("button", { name: "Звіт перевірки" }));
    const report = within(screen.getByRole("dialog"));
    const tick = report.getByRole("checkbox", { name: /Додати у файл сесії запис про аварію/ });
    expect(tick).not.toBeChecked();
    fireEvent.click(report.getByRole("button", { name: "Зберегти файл сесії" }));
    expect(await report.findByText(/Запису про аварію в ньому немає\./)).toBeVisible();
    fireEvent.click(tick);
    fireEvent.click(report.getByRole("button", { name: "Зберегти файл сесії" }));
    expect(await report.findByText(/Запис про аварію теж у ньому\./)).toBeVisible();
    expect(car.asked.filter((what) => what.startsWith("save"))).toEqual(["save Файл сесії ProwlOne", "save Файл сесії ProwlOne with the crash"]);
  });

  it("does not wait for a block whose car is gone", async () => {
    const car = await checked({ crashes: reading() });
    fireEvent.click(key("Аварії"));
    await waitFor(() => expect(said()).toContain("Читаю пам’ять"));
    car.set({ cable: "NO_ADAPTER" });
    await waitFor(() => expect(said()).toContain("Блок подушок не відповів"));
    expect(key("Повторити")).toBeDisabled();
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
      adblue: null,
      timingChain: null,
      crashRecords: crashesTold().told,
      alarmMemory: null,
      terrainModes: null,
      mayBeGateway: [],
      writtenBy: null,
    };
    await checked({ crashes: two(), history: { kept: true, sessions: [earlier], unreadable: 0 } });
    fireEvent.click(key("Аварії"));
    await waitFor(() => expect(said()).toContain("Дві аварії"));
    fireEvent.click(menu("sessions"));
    await waitFor(() => expect(document.querySelectorAll("tbody tr").length).toBeGreaterThan(1));
    const kept = () => Object.fromEntries([...document.querySelectorAll(".bfacts dt")].map((dt) => [dt.textContent, plain(dt.nextElementSibling?.textContent)]));
    const details = screen.getAllByRole("button", { name: /^Деталі/ });
    fireEvent.click(details[0]);
    expect(kept()).toMatchObject({
      "Запис про аварію": "подушки спрацювали, удар спереду ліворуч, 412 увімкнень тому; подушки не спрацювали, удар ззаду, 1 206 увімкнень тому",
      "Що зроблено": expect.stringMatching(/запис про аварію$/),
    });
    fireEvent.click(details[1]);
    expect(kept()["Запис про аварію"]).toBe("аварій не записано");
  });
});

describe("what is said of a crash", () => {
  it("goes by what the record says of the hit, and names no side it does not", () => {
    const of = (more: Parameters<typeof crashed>[0], from = crashed) => told(one({ crashes: [from(more)] })).split(" | ").slice(0, 2).join(" | ");
    expect(of({}, struck)).toBe("Удар без подушок | Авто стояло на гальмі, і в нього в’їхали ззаду. Блок вирішив, що подушки не потрібні.");
    expect(of({ from: null, moments: struck().moments.map((moment) => ({ ...moment, brake: null })) }, struck)).toBe("Удар без подушок | Авто стояло, коли його вдарили. Блок вирішив, що подушки не потрібні.");
    expect(of({ from: "LEFT", moments: crashed().moments.map((moment) => ({ ...moment, brake: false })) })).toBe("Подушки спрацювали | Авто отримало удар з лівого боку на швидкості 54 км/год. Водій не гальмував.");
    expect(of({ outcome: "UNTOLD", from: null, fired: null, odometer: 61_240, isComplete: false })).toBe(
      "Удар записано | Удар стався на швидкості 54 км/год. Останню секунду водій гальмував. Чи спрацювали подушки, запис не каже. Пробіг тоді: 61 240 км. Запис неповний: блок не встиг його дописати.",
    );
    expect(of({ outcome: "OTHERS", fired: [{ part: "DRIVER_BELT", after: 12 }], rolledOver: true })).toBe("Спрацювали лише паски | Авто вдарилося спереду ліворуч на швидкості 54 км/год. Останню секунду водій гальмував. Авто перевернулося.");
    expect(told(one({ crashes: [crashed({ from: null })] }))).toContain("Кузов з усіх боків.");
  });

  it("claims nothing of the car where the block has not told, or is another car's", () => {
    expect(told(null)).toContain("Читаю пам’ять блока подушок");
    expect(told("failed")).toContain("Прочитати не вдалося");
    expect(told(crashesTold({ records: ["NO_ANSWER", "NO_ANSWER"], carNumber: "NOT_COMPARED", faults: null }))).toBe("Блок подушок не відповів | Увімкніть запалювання і натисніть «Повторити».");
    // One that is not given may be the one with the crash in it.
    expect(told(crashesTold({ records: ["NOTHING", "REFUSED"], faults: 3 }))).toBe(
      "Блок запису не дає | На запит він відповів відмовою. Чи були в авто аварії, звідси не видно. | Що перевірити: Спитайте про ремонт.: Огляньте кузов і подушки.: → faults",
    );
    expect(told(crashesTold({ records: ["NOT_UNDERSTOOD", "NOTHING"] }))).toContain("Запис не зрозумілий | Блок подушок щось записав");
    expect(told(one({ carNumber: "ANOTHER" }))).toContain("Блок від іншого авто | Записане в ньому сталося з тією машиною. Про аварії цієї він нічого не знає. | Що перевірити: Спитайте, чому блок міняли.");
    const others = crashesTold({ carNumber: "ANOTHER" });
    expect(told(others)).toContain("Блок від іншого авто | Він зберігає пам’ять тієї машини.");
    expect(tilesOfCrashes(others, null)[0]).toMatchObject({ figure: "0", words: "у цьому блоці жодної" });
    expect(firedText(others, undefined)).toBe("Про це авто блок не знає: він від іншого.");
    expect(factsOfCrashes(others)[0]).toMatchObject({ mark: "BAD", words: "Блок подушок від іншого авто" });
    expect(factsOfCrashes(crashesTold({ carNumber: "UNTOLD", faults: 2 })).map(({ mark, words, note }) => plain(`${mark} ${words}: ${note}`))).toEqual([
      "WAITING Номер авто в блоці подушок: цей блок його не каже",
      "BAD Кодів у блоці подушок: 2: вони серед несправностей",
    ]);
  });

  it("does not make two crashes of two hits of one trip, and says that a record was not read", () => {
    expect(told(two({ oneTrip: true }))).toContain("Два удари за поїздку | Між ними запалювання не вимикали: це могла бути й одна аварія.");
    expect(told(two())).toContain("Дві аварії | Пам’ять блока заповнена, його міняють на новий. | Що перевірити: Чи замінено подушки, паски й блок.: Кузов ззаду.: Кузов спереду ліворуч.");
    expect(told(one({ records: ["READ", "NO_ANSWER"] }))).toMatch(/ \| Другий запис блока прочитати не вдалося\.$/);
  });

  it("breaks the line of the speed where the record has none, and draws no pedal it does not tell of", () => {
    const moments = crashed().moments.map((moment, at) => ({ ...moment, speed: at === 4 ? null : moment.speed, pedal: null }));
    const chart = chartOf(crashed({ moments }))!;
    expect([chart.top, chart.lines.map((line) => line.length), chart.gas]).toEqual([80, [4, 6], null]);
    expect(chart.brake).toEqual([
      { x: 80, width: 10, height: 100 },
      { x: 90, width: 10, height: 100 },
      { x: 98, width: 2, height: 100 },
    ]);
    expect(chartOf(crashed({ moments: [] }))).toBeNull();
  });

  it("draws what is the driver's on the driver's side, and does not guess at it", () => {
    const places = (driver: "LEFT" | "RIGHT" | null) => {
      const { container, unmount } = render(<CarAbove crash={crashed()} driver={driver} />);
      const at = Object.fromEntries([...container.querySelectorAll(".no")].map((no) => [no.textContent, Number(no.querySelector("circle")?.getAttribute("cy"))]));
      const wheels = container.querySelectorAll(".rim ellipse").length;
      unmount();
      return { at, wheels };
    };
    const [left, right, unknown] = [places("LEFT"), places("RIGHT"), places(null)];
    // Laid on its side, the car's left is up: the driver's airbag is above its middle or under it, the left curtain above it in both.
    expect(left.at["3"]).toBeLessThan(160);
    expect(right.at["3"]).toBe(320 - left.at["3"]);
    expect(right.at["5"]).toBe(left.at["5"]);
    expect([left.wheels, right.wheels, unknown.wheels]).toEqual([1, 1, 0]);
    expect(unknown.at).toEqual({ "5": left.at["5"] });
  });

  it("draws no seats at the back of a car that has none", () => {
    const seats = (isTwoSeater: boolean) => {
      const { container, unmount } = render(<CarAbove crash={undefined} driver="LEFT" isTwoSeater={isTwoSeater} />);
      const drawn = [container.querySelectorAll(".seat").length, container.querySelectorAll(".fold").length];
      unmount();
      return drawn;
    };
    expect([seats(false), seats(true)]).toEqual([[8, 1], [6, 0]]);
    expect(["X152", "X250", "L538"].map((programme) => isTwoSeater({ programme }))).toEqual([true, false, false]);
  });

  it("gives the report every hit in a column of its own", () => {
    const { head, lines } = figuresOfCrashes(two().told)!;
    expect(head.map(plain)).toEqual(["Коли", "1 · 412 увімкнень тому", "2 · 1 206 увімкнень тому"]);
    expect(lines.map((line) => line.map(plain))).toEqual([
      ["Удар", "31 км/год, спереду ліворуч", "11 км/год, ззаду"],
      ["Перед ударом", "54 км/год. Останню секунду водій гальмував.", "0 км/год. Водій гальмував усі 5 с до удару."],
      ["Що спрацювало", "Пасок водія 14 мс, Пасок пасажира 14 мс, Подушка водія 18 мс, Колінна подушка 22 мс, Ліва шторка 26 мс", "нічого"],
      ["Паски", "Пристебнуті: водій і пасажир спереду", "Пристебнутий: водій"],
    ]);
    expect(figuresOfCrashes(crashesTold().told)).toBeUndefined();
    expect(endOfCrashes(crashesTold({ records: ["NO_ANSWER", "NO_ANSWER"] }).told)).toBeNull();
    expect(endOfCrashes(crashesTold({ carNumber: "ANOTHER" }).told)).toBe("аварій не записано; блок подушок від іншого авто");
  });

  it("is said in one language at a time", () => {
    const all = () =>
      [null, "failed" as const, crashesTold(), one(), two(), two({ oneTrip: true }), one({ carNumber: "ANOTHER", crashes: [struck()] }), crashesTold({ records: ["REFUSED", "REFUSED"] })]
        .flatMap((seen) => [
          told(seen),
          ...tilesOfCrashes(seen, null).flatMap((tile) => [tile.title, tile.figure, tile.words]),
          ...factsOfCrashes(seen).flatMap((fact) => [fact.words, fact.note ?? ""]),
          ...(seen === null || seen === "failed" ? [] : [endOfCrashes(seen.told) ?? "", ...[figuresOfCrashes(seen.told)].flatMap((all) => (all ? [...all.head, ...all.lines.flat()] : []))]),
        ])
        .join(" ");
    act(() => setLanguage("en"));
    expect(told(one())).toContain("The airbags fired | The car was hit from the front left at 54 km/h. For the last second the driver braked.");
    expect(all()).not.toMatch(/[а-яіїєґ]/i);
    act(() => setLanguage("ru"));
    expect(told(one())).toContain("Подушки сработали | Машина ударилась спереди слева на скорости 54 км/ч. Последнюю секунду водитель тормозил.");
    expect(all()).not.toMatch(/[іїєґ]/i);
  });
});
