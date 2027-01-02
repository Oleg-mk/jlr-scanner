import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";
import { AlarmCar } from "./AlarmCar";
import { causeName, endOfAlarm, figuresOfAlarm, listOfAlarm, oftenOf, orderOfAlarm, tilesOfAlarm } from "./alarmView";
import { App } from "./App";
import { matching, plain as bare, type System } from "./causesView";
import { isSideAwaited } from "./carPlaces";
import type { AlarmCause, AlarmEvent, AlarmMemory, AlarmMemorySnapshot, AlarmSwitch, CarSide } from "./contracts.generated";
import { PAGES, type PageId } from "./pages";
import { CarSession, type Pace } from "./session";
import { advice, alarmTold, causes, complaint, fake, line, read, setOff, type Fake } from "./test/fake";
import { setLanguage, type Language } from "./words";

/** «Сигналізація», the third view of «Пам’ять авто» (ADR-0065; the owner's «Так, будуємо» of 2027-01-01). */
const QUICK: Pace = { watch: 5, follow: 1, askAgain: 5, askFor: 20, volts: 5, restart: 1 };
const checked = async (more: Parameters<typeof fake>[0] = {}): Promise<Fake> => {
  const car = fake({ cable: "ADAPTER_DETECTED", answers: { PCM: read("PCM", { dtcs: [] }) }, ...more });
  render(<App session={new CarSession(car.core, QUICK)} />);
  await screen.findByText(/прочитано \d+/);
  fireEvent.click(menu("mileage"));
  return car;
};
const key = (name: string | RegExp) => screen.getByRole("button", { name });
const menu = (id: PageId) => [...document.querySelectorAll<HTMLElement>(".nav button")][PAGES.findIndex((page) => page.id === id)];
const plain = (text: string | null | undefined) => (text ?? "").replaceAll("\u00a0", " ");
const said = () => plain(document.querySelector(".spdo")?.textContent);
const views = () => [...document.querySelectorAll(".views button")].map((one) => `${one.textContent}${one.getAttribute("aria-pressed") === "true" ? " *" : ""}`);
const tiles = () => [...document.querySelectorAll(".stats > .stat")].map((one) => plain(["div", "strong", "small"].map((part) => one.querySelector(part)?.textContent).join(" | ")));
const facts = () => [...document.querySelectorAll(".crpanel .gbfacts p")].map((one) => plain([one.firstChild, one.querySelector("small")].map((part) => part?.textContent).join(" | ")));
const lines = () => [...document.querySelectorAll(".allist li")].map((one) => plain([...one.children].map((part) => part.textContent).join(" | ")));
const asked = (car: Fake) => car.asked.filter((what) => what === "alarm").length;

/** One night: something hangs on the mirror, and the lorries rock the car as they go by. */
const night = (told: Partial<AlarmMemory> = {}) =>
  alarmTold({
    events: [
      setOff("CABIN", "2026-12-21 05:47"),
      setOff("CABIN", "2026-12-21 04:20"),
      setOff("CABIN", "2026-12-21 03:12"),
      setOff("CABIN", "2026-12-21 02:38"),
      setOff("TILT", "2026-12-21 01:51"),
      setOff("CABIN", "2026-12-21 01:15"),
      setOff("CABIN", "2026-12-21 00:41"),
      setOff("CABIN", "2026-12-20 23:58"),
    ],
    ...told,
  });
/** Two weeks of a switch that takes a closed bonnet for an open one. Its name is made up. */
const BONNET: AlarmSwitch = { cause: "BONNET", value: { ecuFamily: "PCM", identifier: "0x0B01", parameter: "Bonnet switch", isMeasured: false } };
const bonnet = (switches = [BONNET]) =>
  alarmTold(
    { events: [setOff("BONNET", "2026-12-28 07:42"), setOff("BONNET", "2026-12-27 18:05"), setOff("DRIVER_DOOR", "2026-12-19 21:03"), setOff("BONNET", "2026-12-15 09:11")] },
    { switches },
  );

/** What the quarter says, in one line, without a car to ask. */
const told = (seen: AlarmMemorySnapshot | "failed" | null) => {
  const { big, text, todo } = orderOfAlarm(seen);
  return plain(
    [big, text, ...todo.map((step) => [step.title, step.text, ...step.steps, step.start && `[${step.start.words}]`, step.page && `→ ${step.page}`].filter(Boolean).join(": "))].filter(Boolean).join(" | "),
  );
};
/** So many times of these causes, an hour apart in the middle of a day. */
const timesOf = (driver: CarSide | null, ...of: Array<AlarmCause | null>) => alarmTold({ driver, events: of.map((cause, at) => setOff(cause, `2026-12-28 ${18 - at}:00`)) });
const times = (...of: Array<AlarmCause | null>) => timesOf("LEFT", ...of);

beforeEach(() => {
  window.localStorage.clear();
  act(() => setLanguage("uk"));
});

describe("what set the alarm off, as the body's block remembers it (ADR-0065)", () => {
  it.each([
    ["NO_CHECK", "З цього авто пам’ять сигналізації не прочитати", /приблизно з 2010 року/],
    ["NOT_IN_DATA", "Читання пам’яті сигналізації в даних ще немає", /старші за програму/],
    ["NOT_KEPT", "Блок кузова не дає пам’яті сигналізації", /відповів відмовою/],
  ] as const)("is locked where there is nothing to show, and says why: %s", async (offer, head, words) => {
    const car = await checked({ alarmOffer: () => offer });
    expect(document.querySelector(".head h2")).toHaveTextContent("Пам’ять авто");
    expect(views()).toEqual(["Пробіг *", "Аварії", "Сигналізаціяще закрита", "Бездоріжжяще закрита"]);
    fireEvent.click(key(/^Сигналізація/));
    const window = within(screen.getByRole("dialog"));
    expect(window.getByRole("heading")).toHaveTextContent(head);
    expect(window.getByText(words)).toBeVisible();
    fireEvent.click(window.getByRole("button", { name: "Закрити" }));
    expect(views()[0]).toBe("Пробіг *");
    expect(asked(car)).toBe(0);
  });

  it("is read when its view is first opened, and stands until the person asks for it again", async () => {
    const car = await checked({ alarm: night() });
    car.set({ alarm: alarmTold({ read: "WAITING", faults: null }, { state: "RUNNING" }) });
    expect(asked(car)).toBe(0);
    fireEvent.click(key("Сигналізація"));
    await waitFor(() => expect(said()).toBe("ПідсумокПовторитиЧитаю пам’ять блока кузоваЦе кілька секунд. Запалювання не вимикайте."));
    expect(tiles()).toEqual(["Спрацювання | — | зчитую", "Останнє | — | зчитую", "Найчастіше | — | зчитую", "За який час | — | зчитую"]);
    expect(facts()).toEqual(["Пам’ять блока кузова | зчитую…", "Коди в блоці кузова | зчитую…"]);
    car.set({ alarm: night() });
    await waitFor(() => expect(said()).toContain("Рух у салоні"));
    expect(tiles()).toEqual(["Спрацювання | 8 | пам’ятає не більше 8", "Останнє | 05:47 | 21 грудня 2026", "Найчастіше | 7 з 8 | рух у салоні", "За який час | 6 год | усі 8"]);
    expect(plain(document.querySelector(".allist h4")?.textContent)).toBe("Останні 8найновіше вгорі");
    expect(lines().slice(0, 2)).toEqual(["21 грудня 2026 | 05:47 | Рух у салоні", " | 04:20 | Рух у салоні"]);
    expect(lines().slice(-2)).toEqual([" | 00:41 | Рух у салоні", "20 грудня 2026 | 23:58 | Рух у салоні"]);
    expect([...document.querySelectorAll(".crcar .no")].map((one) => plain(one.textContent))).toEqual(["7рух у салоні", "1нахил авто"]);
    expect(said()).toBe(
      "ПідсумокПовторитиРух у салоніСім разів за одну ніч датчик помітив рух у салоні. Ще один раз авто хитнулося. Двері, капот і багажник ні при чому." +
        "Що перевіритиЧи не гойдається щось на дзеркалі.Чи зачинені вікна й люк.Чи не хитають авто вітер або вантажівки.Пошук причини",
    );
    expect(facts()).toEqual(["Час — за годинником авто | якщо він збитий, дата й година теж", "Кодів у блоці кузова немає | "]);
    fireEvent.click(menu("battery"));
    fireEvent.click(menu("mileage"));
    expect(views()).toEqual(["Пробіг", "Аварії", "Сигналізація *", "Бездоріжжяще закрита"]);
    expect(asked(car)).toBe(1);
    fireEvent.click(key("Повторити"));
    await waitFor(() => expect(asked(car)).toBe(2));
  });

  it("leads to the sensor itself, to be tried by hand, and from it back to the alarm", async () => {
    const identifiers = [{ identifier: "0x0B01", parameters: ["Bonnet switch"], units: [""], qualification: "vehicle" as const, parameterTexts: { ukr: ["Вимикач капота"] } }];
    const car = await checked({ alarm: bonnet(), liveLists: () => ({ modules: [{ ecuFamily: "PCM", identifiers, codes: [], beyond: 0 }] }) });
    fireEvent.click(key("Сигналізація"));
    await waitFor(() => expect(said()).toContain("Капот"));
    fireEvent.click(key("Дивитися наживо"));
    // That one alone: it stands on the tile and in the table.
    await waitFor(() => expect(car.asked).toContain("live PCM 0x0B01"));
    expect(screen.getByRole("heading", { name: "Що бачить датчик" })).toBeVisible();
    expect([...document.querySelectorAll(".lvcodes .lvtile .eyebrow")].map((one) => one.textContent)).toEqual(["Вимикач капота"]);
    expect(document.querySelector(".lvcode")).toHaveTextContent(/^Капот.*Відчиніть і зачиніть\. Значення має змінитися обидва рази\./);
    fireEvent.click(key("Додати інші параметри"));
    fireEvent.click(key("← Повернутися до датчика"));
    fireEvent.click(key("Прибрати датчик: Капот"));
    expect(screen.getByRole("heading", { name: "Параметри" })).toBeVisible();
    fireEvent.click(key("← Повернутися до пам’яті авто"));
    expect(views()[2]).toBe("Сигналізація *");
    expect(asked(car)).toBe(1);
  });

  it("is the first thing to look at where the driver complains of it, and that leads here", async () => {
    const car = await checked({
      alarm: night(),
      complaints: () => ({ groups: [{ title: line("Сигналізація", "Alarm", "Сигнализация"), complaints: [complaint("574", line("Спрацьовує без причини", "False alarms", "Ложные срабатывания"))] }] }),
      causes: () => causes([advice("CHECK", "FIRST", { title: null, page: "ALARM_MEMORY" })]),
    });
    fireEvent.click(menu("cause"));
    fireEvent.click(await screen.findByRole("checkbox", { name: "Спрацьовує без причини" }));
    await waitFor(() => expect(document.querySelector(".causes > li")).toHaveTextContent("1ПеревіркаЩо вмикало сигналізаціюблок кузова пам’ятає останні разиВідкрити"));
    expect(document.querySelector(".causesay")).toHaveTextContent("Ось поради до неї самої.");
    fireEvent.click(key("Відкрити"));
    await waitFor(() => expect(said()).toContain("Рух у салоні"));
    expect(views()[2]).toBe("Сигналізація *");
    expect(asked(car)).toBe(1);
    fireEvent.click(key("← Повернутися до пошуку причини"));
    expect(document.querySelector(".head h2")).toHaveTextContent("Пошук причини");
  });

  it("does not wait for a block whose car is gone", async () => {
    const car = await checked({ alarm: alarmTold({ read: "WAITING", faults: null }, { state: "RUNNING" }) });
    fireEvent.click(key("Сигналізація"));
    await waitFor(() => expect(said()).toContain("Читаю пам’ять"));
    car.set({ cable: "NO_ADAPTER" });
    await waitFor(() => expect(said()).toContain("Блок кузова не відповів"));
    expect(key("Повторити")).toBeDisabled();
  });

  it("is told of in the session's history, and every time of it in the report", async () => {
    await checked({ alarm: night() });
    fireEvent.click(key("Сигналізація"));
    await waitFor(() => expect(said()).toContain("Рух у салоні"));
    fireEvent.click(menu("sessions"));
    fireEvent.click(screen.getAllByRole("button", { name: /^Деталі/ })[0]);
    const kept = () => Object.fromEntries([...document.querySelectorAll(".bfacts dt")].map((dt) => [dt.textContent, plain(dt.nextElementSibling?.textContent)]));
    expect(kept()).toMatchObject({ Сигналізація: "8 спрацювань: найчастіше рух у салоні, останнє 21.12.2026 05:47", "Що зроблено": expect.stringMatching(/пам’ять сигналізації$/) });
    expect(figuresOfAlarm(night().told)?.lines.at(-1)?.map(plain)).toEqual(["20.12.2026 23:58", "Рух у салоні"]);
  });
});

describe("the complaint it answers", () => {
  const system = (name: string, ...rows: string[]): System => ({ name, text: bare(name), rows: rows.map((row) => ({ id: row, name: row, codes: [], byCode: false, text: bare(row) })) });
  const LISTS: Record<Language, { list: System[]; itself: string }> = {
    uk: { list: [system("Двигун", "Шум двигуна", "Двигун не заводиться"), system("Сигналізація й ключ", "Сигналізація не вмикається", "Сигналізація спрацьовує без причини", "Ключ не виходить із гнізда")], itself: "Сигналізація спрацьовує без причини" },
    en: { list: [system("Engine", "Engine: Noises", "Will not start"), system("Alarm and key", "Will not arm", "False trigger", "Key will not eject"), system("Messages", "Lamp flashes at ignition-on for a while")], itself: "False trigger" },
    ru: { list: [system("Двигатель", "Шум двигателя", "Не запускается"), system("Сигнализация и ключ", "Не срабатывает", "Ложный триггер", "Ключ не извлекается")], itself: "Ложный триггер" },
  };
  it.each([
    ["uk", ["виє сигналізація", "сигналізація виє всю ніч", "сигналізація вночі", "спрацьовує сигналізація", "сигналізація вмикається сама", "сирена виє вночі"]],
    ["en", ["alarm goes off at night", "the alarm keeps going off for no reason", "false alarm", "alarm at night", "siren at night"]],
    ["ru", ["воет сигнализация", "сигнализация орёт ночью", "срабатывает сигнализация", "сигнализация срабатывает без причины", "сирена ночью"]],
  ] as const)("is found by what a driver says of it: %s", (tongue, typed) => {
    const { list, itself } = LISTS[tongue];
    for (const words of typed) expect([words, matching(list, words, tongue).flatMap(({ rows }) => rows.map(({ name }) => name))]).toEqual([words, expect.arrayContaining([itself])]);
  });
  it("is not what one is led to by words of something else", () => {
    const found = (words: string, tongue: Language) => matching(LISTS[tongue].list, words, tongue).flatMap(({ rows }) => rows.map(({ name }) => name));
    expect(found("не заводиться вночі", "uk")).toEqual(["Двигун не заводиться"]);
    expect(found("will not start at night", "en")).toEqual(["Will not start"]);
    expect(found("не срабатывает сигнализация", "ru")).toEqual(["Не срабатывает"]);
  });
});

describe("what is said of the alarm", () => {
  it("is a sensor that is wrong, where a thing that opens was taken for open", () => {
    const steps = "Що перевірити: Чи зачиняється до кінця.: Чи пише про це панель приладів.";
    expect(told(bonnet())).toBe(`Капот | Тричі блок вирішив, що капот відчинено. Якщо це не так, помиляється датчик. | ${steps}: Чи бачить датчик, що зачинено.: [Дивитися наживо]`);
    expect(told(bonnet([]))).toBe(`Капот | Тричі блок вирішив, що капот відчинено. Якщо це не так, помиляється датчик. | ${steps}: Датчик і дроти до нього.: → cause`);
    // A door and its lock are one thing, and it is spoken of by what was there the most.
    expect(told(times("DRIVER_LOCK", "DRIVER_DOOR", "DRIVER_LOCK", "CABIN", "CABIN"))).toBe(
      "Двері водія | Тричі блок вирішив, що двері водія відімкнено. Якщо це не так, помиляється датчик. | Що перевірити: Чи замикаються двері до кінця.: Замок, його датчик і дроти до нього.: → cause",
    );
  });

  it("is motion, which both of its sensors may feel, and the doors are cleared only where none of them was open", () => {
    expect(told(times("TILT", "TILT"))).toBe(
      "Нахил авто | Двічі датчик помітив, що авто хитнулося. Двері, капот і багажник ні при чому. | Що перевірити: Чи не хитають авто вітер або вантажівки.: Чи не піднімали й не буксирували авто.: → cause",
    );
    expect(told(times("TILT", "CABIN"))).toMatch(/^Нахил авто \| Один раз датчик помітив, що авто хитнулося\. Ще один раз помічено рух у салоні\. Двері/);
    expect(told(times("CABIN", "CABIN", "TAILGATE"))).not.toContain("ні при чому");
  });

  it("names no cause where none stands out, and none that the block has not told", () => {
    expect(told(times("BONNET", "CABIN", "TAILGATE"))).toMatch(/^Причини різні \| Жодна не повторюється частіше за інші\./);
    expect(tilesOfAlarm(times("BONNET", "CABIN", "TAILGATE"))[2]).toMatchObject({ figure: "—", words: "причини різні" });
    expect(tilesOfAlarm(times("BONNET", "TAILGATE"))[2]).toMatchObject({ figure: "1 з 2", words: "капот і багажник" });
    expect(told(times(null))).toContain("Невідома причина | Блок записав причину, якої DX не знає. | Допоможіть її розібрати");
    expect(listOfAlarm(times(null))?.rows[0].words).toBe("Невідома причина №24");
    expect(told(times("START"))).toContain("Один раз блок помітив спробу запустити двигун.");
    expect(told(times("MODULE"))).toContain("Один раз блок помітив, що від’єднали інший блок.");
    expect(told(times("PANIC"))).toContain("Один раз натиснули кнопку тривоги на ключі.");
    expect(told("failed")).toContain("Прочитати не вдалося");
    expect(told(alarmTold({ read: "NO_ANSWER" }))).toBe("Блок кузова не відповів | Увімкніть запалювання і натисніть «Повторити».");
    // «Not now» is no word of there being nothing.
    expect(told(alarmTold({ read: "NOT_NOW" }))).toContain("Блок відповів: не зараз | Пам’ять у нього є");
    expect(told(alarmTold({ read: "REFUSED" }))).toContain("Блок пам’яті не дає");
    expect(told(alarmTold({ read: "NOT_UNDERSTOOD" }))).toContain("Пам’ять не зрозуміла");
    expect(told(alarmTold())).toBe("Не спрацьовувала | У пам’яті блока кузова немає жодного разу. | Чи можна цьому вірити?: Порожньо буде й тоді, коли пам’ять стерли або блок замінили.: → cause");
    expect([alarmTold({ read: "NO_ANSWER" }), alarmTold({ read: "NOT_NOW" })].map(({ told: one }) => endOfAlarm(one))).toEqual([null, null]);
    expect(endOfAlarm(alarmTold().told)).toBe("жодного спрацювання в пам’яті");
    expect(plain(endOfAlarm(times("BONNET").told))).toBe("1 спрацювання: капот, 28.12.2026 18:00");
  });

  it("says of the time only what the block has written down", () => {
    const span = (...events: AlarmEvent[]) => Object.values(tilesOfAlarm(alarmTold({ events }))[3]).slice(1).map(plain);
    expect(span(setOff("CABIN", "2026-12-28 07:42"), setOff("CABIN", "2026-12-15 09:11"))).toEqual(["13 днів", "усі 2"]);
    expect(span(setOff("CABIN", "2026-12-28 07:42"), setOff("CABIN", "2026-12-28 07:20"))).toEqual(["22 хв", "усі 2"]);
    expect(span(setOff("CABIN", "2026-12-28 07:42"))).toEqual(["—", "лише одне спрацювання"]);
    // Its clock was put back, or the day is not one.
    expect(span(setOff("CABIN", "2026-12-15 09:11"), setOff("CABIN", "2026-12-28 07:42"))).toEqual(["—", "з дат не видно"]);
    expect(span(setOff("CABIN", "07:42"), setOff("CABIN", "2026-12-28 07:20"))).toEqual(["—", "з дат не видно"]);

    const hours = alarmTold({ hasDays: false, events: [setOff("TAILGATE", "05:12", { halfDay: true }), setOff("TAILGATE", "22:40")] });
    expect(tilesOfAlarm(hours).map(({ figure, words }) => `${figure} ${words}`)).toEqual(["2 пам’ятає не більше 8", "05:12 день не записано", "2 з 2 багажник", "— день не записано"]);
    expect(listOfAlarm(hours)).toMatchObject({ title: "Усі спрацювання", note: "найновіше вгорі, день не записано, ранок чи вечір, не видно", hasDays: false });
    // No night is made of hours without a day, nor of two nights.
    expect(told(hours)).toContain("Двічі блок вирішив");
    expect(told(alarmTold({ events: [setOff("CABIN", "2026-12-22 01:10"), setOff("CABIN", "2026-12-21 01:10")] }))).toContain("| Двічі датчик");
  });

  it("is said in one language at a time", () => {
    const every: AlarmCause[] = [
      ...(["DRIVER_DOOR", "PASSENGER_DOOR", "REAR_LEFT_DOOR", "REAR_RIGHT_DOOR", "DRIVER_LOCK", "PASSENGER_LOCK", "REAR_LEFT_LOCK", "REAR_RIGHT_LOCK"] as const),
      ...(["REAR_DRIVER_LOCK", "REAR_PASSENGER_LOCK", "BONNET", "TAILGATE", "TAILGATE_GLASS", "LOWER_TAILGATE", "ROOF", "CABIN", "TILT", "START", "MODULE", "PANIC"] as const),
    ];
    const all = () =>
      [null, "failed" as const, alarmTold(), night(), bonnet(), bonnet([]), times(null), times("BONNET", "CABIN", "START"), ...every.map((cause) => times(cause)), ...(["NO_ANSWER", "NOT_NOW", "REFUSED", "NOT_UNDERSTOOD"] as const).map((one) => alarmTold({ read: one }))]
        .flatMap((seen) => [told(seen), ...tilesOfAlarm(seen).flatMap(({ title, figure, words }) => [title, figure, words]), ...(listOfAlarm(seen)?.rows ?? []).map(({ words }) => words), seen === null || seen === "failed" ? "" : (endOfAlarm(seen.told) ?? "")])
        .concat(every.map(causeName))
        .join(" ");
    act(() => setLanguage("en"));
    expect(told(night())).toContain("Movement inside | Seven times in one night the sensor noticed movement inside. The car also rocked once. The doors, the bonnet and the boot have nothing to do with it.");
    expect(all()).not.toMatch(/[а-яіїєґ]/i);
    act(() => setLanguage("ru"));
    expect(told(bonnet())).toContain("Капот | Трижды блок решил, что капот открыт. Если это не так, ошибается датчик.");
    expect(all()).not.toMatch(/[іїєґ]/i);
  });
});

describe("the places on the car", () => {
  const drawn = (driver: CarSide | null, ...of: AlarmCause[]) => {
    const things = oftenOf(timesOf(driver, ...of));
    const { container, unmount } = render(<AlarmCar things={things} driver={driver} isTwoSeater={false} />);
    const at = [...container.querySelectorAll(".no")].map((one) => {
      const [circle, words] = [one.querySelector("circle")!, one.querySelector(".alsay")];
      return { x: Number(circle.getAttribute("cx")), isOver: Number(circle.getAttribute("cy")) < 160, words: words?.textContent ?? null };
    });
    unmount();
    return { at, isAwaited: isSideAwaited(things, driver) };
  };

  it("are on the driver's side where they are the driver's, and are not guessed at", () => {
    // Laid on its side, the car's left is up.
    expect(drawn("LEFT", "DRIVER_DOOR").at[0].isOver).toBe(true);
    expect(drawn("RIGHT", "DRIVER_DOOR").at[0].isOver).toBe(false);
    expect(drawn("RIGHT", "PASSENGER_DOOR").at[0].isOver).toBe(true);
    expect(drawn("RIGHT", "REAR_LEFT_DOOR").at[0].isOver).toBe(true);
    expect(drawn("RIGHT", "REAR_DRIVER_LOCK").at[0]).toMatchObject({ isOver: false, words: "задні праві двері" });
    expect(drawn(null, "DRIVER_DOOR", "BONNET")).toMatchObject({ at: [{ words: "капот" }], isAwaited: true });
    expect(drawn(null, "BONNET").isAwaited).toBe(false);
    // Neither a button of the key nor another block has a place on it.
    expect(drawn("LEFT", "PANIC", "MODULE")).toEqual({ at: [], isAwaited: false });
  });

  it("keep their numbers and their words apart, however many there are", () => {
    for (const driver of ["LEFT", "RIGHT"] as const) {
      const { at } = drawn(driver, "DRIVER_DOOR", "PASSENGER_DOOR", "REAR_LEFT_DOOR", "REAR_RIGHT_DOOR", "BONNET", "TAILGATE", "ROOF", "CABIN", "TILT", "START");
      expect(at).toHaveLength(10);
      for (const isOver of [true, false]) {
        const row = at.filter((one) => one.isOver === isOver).map(({ x }) => x).sort((a, b) => a - b);
        for (const [one, next] of row.slice(1).map((x, before) => [row[before], x])) expect(next - one).toBeGreaterThanOrEqual(28);
        // And none of them out of the picture.
        expect(row[0]).toBeGreaterThanOrEqual(-2);
        expect(row.at(-1)).toBeLessThanOrEqual(478);
      }
    }
    expect(drawn("LEFT", "BONNET", "CABIN").at.map(({ words }) => words)).toEqual(["капот", "рух у салоні"]);
  });
});
