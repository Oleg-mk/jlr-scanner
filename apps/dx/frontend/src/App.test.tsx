import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { App } from "./App";
import { serverSaid } from "./net";
import { CarSession, type Pace } from "./session";
import { batteryRead, behind, charge, CODE, code, CONFIGURATION, DISCOVERY, fake, kept, kilometres, named, OTHER, read, setting, silent, sky, VIN, type Fake } from "./test/fake";
import { setLanguage } from "./words";

const QUICK: Pace = { watch: 5, follow: 1, askAgain: 5, askFor: 20, volts: 5, restart: 1 };
const open = (car: Fake) => render(<App session={new CarSession(car.core, QUICK)} />);
const checked = () => screen.findByText(/прочитано \d+/);
const key = (name: string | RegExp) => screen.getByRole("button", { name });
/** The keys at the page's head. */
const atHead = () => [...document.querySelectorAll(".headbtns button")].map((one) => one.textContent);
const tile = (label: string) => screen.getByText(label, { selector: ".stat .eyebrow" }).closest(".stat") as HTMLElement;
/** To the digital model's page, and there the one car of the catalogue that a search leaves. */
const onModel = async () => {
  fireEvent.click(await screen.findByRole("button", { name: "Цифрова модель" }));
  fireEvent.change(screen.getByRole("searchbox", { name: "Пошук моделі" }), { target: { value: "disc 2011" } });
  fireEvent.click(within(screen.getByRole("group", { name: "Каталог" })).getByRole("button", { name: "Discovery 4" }));
  await screen.findByText("DX перевірить блоки, як у справжньому авто. Числа вигадані.");
};

beforeEach(() => {
  window.localStorage.clear();
  act(() => setLanguage("uk"));
});

describe("the leopard", () => {
  it("is of one drawing on the first page and in the corner of every page, with the rain of codes behind it (2026-12-27)", async () => {
    open(fake({ identity: () => named(null, null) }));
    await screen.findByRole("heading", { name: "Під’єднайте кабель" });
    expect(document.querySelector(".hero .emblem")?.getAttribute("src")).toMatch(/prowlone-dx-wide/);
    const corner = document.querySelector(".side .brand .emblem");
    expect(corner?.getAttribute("src")).toMatch(/prowlone-dx-corner/);
    // A screen set to larger words takes the drawing of twice the size, and not the small one stretched.
    expect(corner?.getAttribute("srcset")).toMatch(/prowlone-dx-corner-2x\S* 2x/);
  });
});

describe("the overview", () => {
  it("says what the person does, step by step, until the car speaks", async () => {
    const car = fake({ identity: () => named(null, null) });
    open(car);
    expect(await screen.findByRole("heading", { name: "Під’єднайте кабель" })).toBeVisible();
    expect(tile("Блоків відомо")).toHaveTextContent("—");
    car.set({ cable: "ADAPTER_DETECTED" });
    expect(await screen.findByRole("heading", { name: "Увімкніть запалювання" })).toBeVisible();
    expect(await screen.findByRole("button", { name: "Спробувати ще раз" })).toBeVisible();
    expect(screen.getByText("підключено")).toBeVisible();
  });

  it("says of the cable what the core has found, and of none that it is there (2026-12-31)", async () => {
    // Pulled out before the car was read: to the core that is an error until the cable is back.
    const car = fake({ cable: "ERROR", trouble: "ADAPTER_DISCONNECTED" });
    open(car);
    await waitFor(() => expect(car.asked.filter((one) => one === "look").length).toBeGreaterThan(3));
    expect(screen.getByRole("heading", { name: "Під’єднайте кабель" })).toBeVisible();
    expect(screen.queryByText(/^Кабель є/)).toBeNull();
    car.set({ trouble: "DISCOVERY_FAILED" });
    expect(await screen.findByRole("heading", { name: "Не вдалося перевірити, чи є кабель" })).toBeVisible();
    expect(screen.queryByText(/^Кабель є/)).toBeNull();
    car.set({ trouble: "ADAPTER_ALREADY_IN_USE" });
    expect(await screen.findByRole("heading", { name: "Кабель зайнятий" })).toBeVisible();
    expect(screen.getByText("зайнятий")).toBeVisible();
    car.set({ trouble: "UNABLE_TO_OPEN_ADAPTER" });
    expect(await screen.findByRole("heading", { name: "Кабель не відповідає" })).toBeVisible();
    expect(screen.getByText("Кабель є, але під’єднатися не вдалося. Вийміть його з комп’ютера і вставте знову.")).toBeVisible();
    // And a page that waits for the cable says the same.
    fireEvent.click(await screen.findByRole("button", { name: /^Несправності/ }));
    expect(within(await screen.findByRole("dialog")).getByText("Кабель не відповідає")).toBeVisible();
  });

  it("shows the car that named itself, its blocks, its codes and its kilometres", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    open(car);
    await checked();
    expect(screen.getByRole("heading", { name: "Discovery 4 5,0 V8" })).toBeVisible();
    expect(screen.getByText("L319 · 2011")).toBeVisible();
    expect(screen.getByText("VIN: SALLAAA43AA000000")).toBeVisible();
    expect(tile("Блоків відомо")).toHaveTextContent(/5.*3 відповідають · 1 за шлюзом · 1 поки не читаємо/);
    expect(tile("Без кодів")).toHaveTextContent(/2.*з 3 блоків, що відповіли/);
    expect(tile("Коди несправностей")).toHaveTextContent(/1.*у 1 блоці/);
    expect(tile("Не відповідають")).toHaveTextContent(/0.*усі опитані відповіли/);
    expect(key(/Пробіг 150 134 км · однаковий у 2 блоках/)).toBeVisible();
    // The number settled the engine: there is nothing to choose.
    expect(screen.queryByText("Двигун", { selector: ".eyebrow" })).toBeNull();
    fireEvent.click(key("До кодів несправностей →"));
    expect(screen.getByRole("heading", { name: "Коди несправностей", level: 2 })).toBeVisible();
  });

  it("asks for the reading again where a whole line was silent, and says what is known of it", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", answers: { ABS: silent("ABS"), PCM: silent("PCM"), RLM: silent("RLM") } });
    open(car);
    await checked();
    expect(screen.getByText(/Лінія HS-CAN мовчить: не відповів жоден блок із 3, за 3 с на ній нічого не чути/)).toBeVisible();
    expect(tile("Не відповідають")).toHaveTextContent(/3.*3 на лінії HS-CAN/);
    car.set({ answers: {} });
    fireEvent.click(key("Перевірити ще раз"));
    await waitFor(() => expect(tile("Без кодів")).toHaveTextContent(/^Без кодів3/));
  });

  it("warns of a low battery after two readings", async () => {
    open(fake({ cable: "ADAPTER_DETECTED", millivolts: 11_300 }));
    expect(await screen.findByText(/Низька напруга акумулятора: опустилася до 11,3 В, нижче 11,6 В/)).toBeVisible();
  });

  it("says that the cable is in no car while it sees no battery, asks the car nothing, warns of nothing, and goes on by itself", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", millivolts: 3_400 });
    open(car);
    expect(await screen.findByRole("heading", { name: "Вставте кабель у діагностичний роз’єм авто" })).toBeVisible();
    expect(screen.getByText(/Якщо кабель уже там, акумулятор розряджений повністю/)).toBeVisible();
    expect(document.querySelector(".status")).toHaveTextContent("АКБ —");
    expect(screen.queryByText(/Низька напруга акумулятора/)).toBeNull();
    expect(car.asked).not.toContain("identify");
    car.set({ millivolts: 12_600 });
    await checked();
    expect(car.asked).toContain("identify");
    expect(screen.getByRole("heading", { name: "Discovery 4 5,0 V8" })).toBeVisible();
  });

  it("says of the ignition what the car says of it, and leaves a car alone whose ignition stays off (2027-01-01)", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", ignition: "ACCESSORY" });
    open(car);
    await checked();
    const bar = () => document.querySelector(".status");
    await waitFor(() => expect(bar()).toHaveTextContent("Запалювання не повністю"));
    expect(screen.getByText(/^Запалювання ввімкнено не повністю/)).toBeVisible();
    car.set({ ignition: "RUNNING" });
    await waitFor(() => expect(bar()).toHaveTextContent("Запалювання увімкнено"));
    expect(screen.queryByText(/^Запалювання ввімкнено не повністю/)).toBeNull();
    car.set({ ignition: "OFF" });
    await waitFor(() => expect(bar()).toHaveTextContent("Запалювання вимкнено"));
    // Requests would keep it awake: after a while it is asked no more, and what is not asked is not known.
    await waitFor(() => expect(bar()).toHaveTextContent("Запалювання —"));
    const then = car.ignitions();
    await act(() => new Promise((over) => setTimeout(over, 60)));
    expect(car.ignitions()).toBe(then);
    // A check made anew asks anew; and a car that does not tell is not said to have it on.
    car.set({ ignition: null });
    fireEvent.click(screen.getByRole("button", { name: "Перевірити ще раз" }));
    await waitFor(() => expect(car.ignitions()).toBeGreaterThan(then));
    await checked();
    expect(bar()).toHaveTextContent("Запалювання —");
  });

  it("keeps what was read when the cable leaves the car, does nothing with the car meanwhile, and meets the same car when it is back", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    open(car);
    await checked();
    fireEvent.click(key(/^Несправності/));
    expect(screen.getByRole("button", { name: /Стерти коди в 1 блоці/ })).toBeVisible();
    car.set({ millivolts: 2_300 });
    await waitFor(() => expect(document.querySelector(".status")).toHaveTextContent("АКБ —"));
    expect(screen.getByText(/Кабель не в авто: прочитане лишається для перегляду/)).toBeVisible();
    expect(screen.queryByRole("button", { name: /Стерти коди/ })).toBeNull();
    expect(document.querySelector(".status")).toHaveTextContent("Запалювання —");
    const asked = car.asked.filter((one) => one === "identify").length;
    car.set({ millivolts: 12_600 });
    await waitFor(() => expect(car.asked.filter((one) => one === "identify").length).toBeGreaterThan(asked));
    // The same car, met again by its number: what was read of it was read over the link before, and is read again
    // before anything is done with it (the re-audit of 2026-12-22, finding 12).
    fireEvent.click(await screen.findByRole("button", { name: "Прочитати коди знову" }));
    expect(await screen.findByRole("button", { name: /Стерти коди в 1 блоці/ })).toBeVisible();
    expect(screen.queryByText(/Кабель не в авто/)).toBeNull();
  });

  it("does nothing with a car that gives no number until it is checked again", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    open(car);
    await checked();
    car.set({ millivolts: 2_300 });
    await screen.findByText(/Кабель не в авто/);
    car.set({ identity: () => named(null, null), millivolts: 12_600 });
    expect(await screen.findByText(/Авто на кабелі ще не впізнане як прочитане/)).toBeVisible();
    fireEvent.click(key(/^Несправності/));
    expect(screen.queryByRole("button", { name: /Стерти коди/ })).toBeNull();
  });

  it("asks for the code of the letter, says why the data did not come, and what a code opens", async () => {
    const [car, server] = [fake({ data: "NOT_LOADED", copy: [] }), sky({ refuses: "ended", models: null })];
    render(<App session={new CarSession(car.core, QUICK, server.cloud)} />);
    const field = await screen.findByRole("textbox", { name: "Код доступу" });
    fireEvent.click(key("Завантажити дані"));
    expect(field).toHaveFocus();
    expect(server.asked).toEqual([]);
    fireEvent.change(field, { target: { value: CODE } });
    fireEvent.click(key("Завантажити дані"));
    expect(await screen.findByText(/Цей код уже не діє/)).toBeVisible();
    expect(screen.getByRole("textbox", { name: "Код доступу" })).toHaveValue(CODE);
    server.set({ refuses: undefined });
    fireEvent.click(key("Завантажити дані"));
    expect(await screen.findByRole("heading", { name: "Під’єднайте кабель" })).toBeVisible();
    server.set({ refuses: "model", models: ["L319"] });
    car.set({ cable: "ADAPTER_DETECTED" });
    expect(await screen.findByRole("heading", { name: "Discovery 4: даних ще немає" })).toBeVisible();
    expect(screen.getByText(/Ваш код відкриває: Discovery 3, Discovery 4/)).toBeVisible();
    server.set({ refuses: undefined });
    fireEvent.click(key("Спробувати ще раз"));
    await checked();
  });

  it("says beside the voltage whether there is the internet, and until when the data open", async () => {
    const line = vi.spyOn(navigator, "onLine", "get").mockReturnValue(true);
    try {
      open(fake());
      const until = /Дані на цьому комп’ютері діють до 25\.01\.2027/;
      expect(await screen.findByRole("img", { name: /^онлайн\. Інтернет є\. Дані/ })).toHaveAttribute("title", expect.stringMatching(until));
      act(() => {
        line.mockReturnValue(false);
        window.dispatchEvent(new Event("offline"));
      });
      expect(screen.getByRole("img", { name: /^офлайн\. Інтернету немає\./ })).toHaveAttribute("title", expect.stringMatching(until));
      // The computer is on a network again and our server is not to be had: said as that, and not as no internet.
      act(() => {
        line.mockReturnValue(true);
        window.dispatchEvent(new Event("online"));
        serverSaid(false);
      });
      expect(screen.getByRole("img", { name: /^офлайн\. Сервер ProwlOne не відповідає\./ })).toBeVisible();
    } finally {
      act(() => serverSaid(true));
      line.mockRestore();
    }
  });

  it("asks for the data file when there is none", async () => {
    const car = fake({ data: "NOT_LOADED" });
    open(car);
    fireEvent.click(await screen.findByRole("button", { name: "Вибрати файл" }));
    await waitFor(() => expect(car.asked).toContain("load C:/chosen.zip"));
  });
});

describe("the faults", () => {
  it("are cleared by block, after a person has read what will be done and said yes", async () => {
    const car = fake({
      cable: "ADAPTER_DETECTED",
      answers: { PCM: read("PCM", { dtcs: [code("P0171-00"), code("P0100-00", "08")] }), ABS: read("ABS", { dtcs: [code("C0030-00", "50")] }) },
    });
    open(car);
    await checked();
    fireEvent.click(key(/Несправності 3/));
    expect(screen.getByRole("heading", { name: "3 коди у 2 блоках" })).toBeVisible();
    expect(key("Стерти коди в 2 блоках")).toBeVisible();
    fireEvent.click(screen.getByRole("checkbox", { name: "Вибрати блок PCM" }));
    const clear = key("Стерти коди у вибраних блоках (1)");
    fireEvent.click(clear);
    const window_ = screen.getByRole("dialog", { name: "Стерти коди несправностей" });
    expect(within(window_).getByText("PCM — Двигун")).toBeVisible();
    expect(within(window_).getByText("Дія виконується на ваш власний ризик.")).toBeVisible();
    expect(within(window_).getByRole("button", { name: "Скасувати" })).toHaveFocus();
    expect(car.asked).not.toContain("consent on");
    fireEvent.click(within(window_).getByRole("button", { name: "Стерти" }));
    expect(await screen.findByText("Коди стерто, блок PCM прочитано знову. У цьому блоці кодів не лишилося.")).toBeVisible();
    fireEvent.click(screen.getByRole("button", { name: "Закрити" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(screen.getByRole("heading", { name: "1 код у 1 блоці" })).toBeVisible();
    expect(car.asked.filter((what) => what.startsWith("clear"))).toEqual(["clear PCM"]);
  });

  it("say that a block which gave no answer to the clear is not known to be cleared, and show what it held when read again (2026-12-22)", async () => {
    const car = fake({
      cable: "ADAPTER_DETECTED",
      answers: { PCM: read("PCM", { dtcs: [code("P0171-00"), code("P0100-00", "08")] }) },
      clear: () => ({ state: "UNKNOWN", codesAfter: [code("P0100-00", "08")] }),
    });
    open(car);
    await checked();
    fireEvent.click(key(/Несправності 2/));
    fireEvent.click(key(/Стерти коди в 1/));
    const window_ = screen.getByRole("dialog", { name: "Стерти коди несправностей" });
    fireEvent.click(within(window_).getByRole("button", { name: "Стерти" }));
    expect(await within(window_).findByText(/Без відповіді на стирання: PCM/)).toBeVisible();
    expect(within(window_).queryByText(/Коди стерто/)).toBeNull();
    expect(within(window_).queryByText(/Не стерто/)).toBeNull();
    // The clear named the link of the read the person saw.
    expect(car.requests.clears).toEqual([{ ecuFamily: "PCM", link: 1 }]);
    fireEvent.click(within(window_).getByRole("button", { name: "Закрити" }));
    expect(screen.getByRole("heading", { name: "1 код у 1 блоці" })).toBeVisible();
    // The history and the report tell of it, with what the check had found before it (2027-01-01).
    fireEvent.click(key("Історія сесій"));
    const row = within(screen.getByRole("table")).getAllByRole("row")[1];
    expect(row).toHaveTextContent("перевірка блоків, стирання без відповіді (1 блок)");
    fireEvent.click(within(row).getByRole("button", { name: "Деталі" }));
    fireEvent.click(key("Відкрити звіт"));
    const report = screen.getByRole("dialog");
    expect(within(report).getByText("P0171-00")).toBeVisible();
    expect(within(report).getByText("Без відповіді на стирання: PCM.")).toBeVisible();
    expect(within(report).getByText("Після повторного читання:").nextElementSibling).toHaveTextContent("P0100-00");
    expect(report).not.toHaveTextContent("Стерто коди");
  });

  it("say that a block not read again after the clear is not known, and do not call it clean", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", clear: () => ({ codesAfter: null }) });
    open(car);
    await checked();
    fireEvent.click(key(/Несправності 1/));
    fireEvent.click(key("Стерти коди в 1 блоці"));
    const window_ = screen.getByRole("dialog", { name: "Стерти коди несправностей" });
    fireEvent.click(within(window_).getByRole("button", { name: "Стерти" }));
    expect(await screen.findByText("Коди стерто в PCM, але прочитати знову не вдалося: що там тепер, невідомо.")).toBeVisible();
    expect(screen.queryByText(/кодів не лишилося/)).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Закрити" }));
    // The block is neither one with those codes nor one with none: it did not answer the read after the clear.
    fireEvent.click(key(/^Огляд/));
    // Before the clear two blocks answered with none; the cleared one does not join them unread.
    expect(tile("Без кодів")).toHaveTextContent(/^Без кодів2/);
  });

  it("are explained where there are words of ours for them", async () => {
    open(fake({ cable: "ADAPTER_DETECTED" }));
    await checked();
    fireEvent.click(key(/Несправності 1/));
    expect(screen.queryByText("Що це означає")).toBeNull();
    expect(screen.getByText("P0171-00")).toBeVisible();
  });

  it("say when each was set, by the block's own record, and are gathered by the kilometres they came at (2026-12-26)", async () => {
    const volts = (value: string) => ({ name: "Vehicle battery voltage", raw: 1, value, unit: "V", state: null, note: null });
    const first = { kilometres: 149_000, kilometresAgo: 1_134, atUnixMs: new Date(2026, 11, 2, 14, 5).getTime(), readings: [volts("11.50")] };
    const last = { kilometres: 150_100, kilometresAgo: 34, atUnixMs: new Date(2026, 11, 22, 8, 12).getTime(), readings: [volts("12.25")] };
    const counters = { cyclesSinceLast: 12, passedSinceLast: 11, cyclesSinceFirst: 200, occurrences: 3, testNow: -128 };
    open(
      fake({
        cable: "ADAPTER_DETECTED",
        answers: { PCM: read("PCM", { dtcs: [code("P0171-00"), code("U0100-00", "08")] }), ABS: read("ABS", { dtcs: [code("C0040-00", "08"), code("U0121-00", "08")] }) },
        records: [
          kept("PCM", "P0171-00", null, null, { first, last, counters, event: 2 }),
          kept("PCM", "U0100-00", 20_134, 20_134, { event: 1, counters: { ...counters, cyclesSinceLast: 9, passedSinceLast: 0, cyclesSinceFirst: 1, occurrences: 5 } }),
          kept("ABS", "C0040-00", 1_133.6, 0.4, { event: 2 }),
          // A block that keeps nothing with a code: nothing is said of it.
          kept("ABS", "U0121-00", null, null),
        ],
      }),
    );
    await checked();
    fireEvent.click(key(/^Несправності/));
    const row = (name: string) => screen.getByText(name).closest("tr") as HTMLElement;
    const lastTime = (name: string) => row(name).querySelector("[data-l='Востаннє']") as HTMLElement;
    /** The names of the columns, each with what gives it its width. */
    const columns = () => [...document.querySelectorAll(".faulttable > thead th")].map((one) => [one.textContent, one.className]);
    const rest = [["Код", "num"], ["Опис", ""], ["Востаннє", "by"], ["Стан", "st"]];
    expect(columns()).toEqual([["Блок", "by"], ["Вперше", "by"], ...rest]);
    expect(row("P0171-00").querySelector("[data-l='Вперше']")).toHaveTextContent("149 000 км1 134 км тому · 02.12.2026");
    expect(row("U0121-00").querySelector("[data-l='Вперше']")).toHaveTextContent("—");
    expect(lastTime("P0171-00")).toHaveTextContent("34 км тому150 100 км · 22.12.2026");
    expect(lastTime("U0100-00")).toHaveTextContent("20 134 км тому130 000 км");
    expect(lastTime("C0040-00")).toHaveTextContent("на цьому ж пробігу150 134 км");
    expect(lastTime("U0121-00")).toHaveTextContent("—");
    expect(within(row("U0121-00")).queryByRole("button")).toBeNull();

    fireEvent.click(within(row("P0171-00")).getByRole("button"));
    const cells = [...document.querySelectorAll(".whens tr")].map((line) => [...line.children].map((cell) => cell.textContent));
    expect(cells).toEqual([
      ["", "Вперше", "Востаннє"],
      ["Пробіг", "149 000 км1 134 км тому", "150 100 км34 км тому"],
      ["Дата", "2 грудня 202614:05", "22 грудня 202608:12"],
      ["Vehicle battery voltage", "11,50 В", "12,25 В"],
      ["Виникав", "3 рази"],
      ["Робочих циклів від останнього разу", "12"],
      ["З них без збою", "11"],
      ["Робочих циклів від першого разу", "200"],
      ["Перевірка блока зараз", "несправності не бачить"],
    ]);
    const atOdds = "Лічильники блока не сходяться між собою, тож покладатися на них не варто.";
    expect(screen.queryByText(atOdds)).toBeNull();
    // Nine cycles since the last time and one since the first: both cannot be.
    fireEvent.click(within(row("U0100-00")).getByRole("button"));
    expect(screen.getByText(atOdds)).toBeVisible();
    fireEvent.click(within(row("P0171-00")).getByRole("button"));
    // One moment is one column.
    fireEvent.click(within(row("U0100-00")).getByRole("button"));
    expect(document.querySelector(".whens thead")).toHaveTextContent(/^Вперше і востаннє$/);

    fireEvent.click(key("За пробігом"));
    // What the rows are gathered by stands first; no column changes its width for it (2026-12-27).
    expect(columns()).toEqual([["Вперше", "by"], ["Блок", "by"], ...rest]);
    const lines = [...document.querySelectorAll(".faulttable > tbody > tr:not(.explain)")].map((line) => [...line.children].slice(0, -1).map((cell) => cell.textContent));
    expect(lines.map((line) => line.slice(0, line.length - 2))).toEqual([
      ["149 000 км1 134 км тому · 02.12.2026", expect.stringContaining("PCM"), "P0171-00"],
      [expect.stringContaining("ABS"), "C0040-00"],
      ["130 000 км20 134 км тому", expect.stringContaining("PCM"), "U0100-00"],
      ["Пробіг не записано", expect.stringContaining("ABS"), "U0121-00"],
    ]);
    // The report has both times of every code that has them.
    fireEvent.click(key(/^Огляд/));
    fireEvent.click(key("Звіт перевірки"));
    expect(within(screen.getByRole("dialog")).getByText("вперше: 149 000 км, 02.12.2026")).toBeVisible();
    expect(within(screen.getByRole("dialog")).getByText("востаннє: 150 100 км, 22.12.2026")).toBeVisible();
  });

  it("have neither the column nor the choice on a car whose blocks keep nothing with them", async () => {
    open(fake({ cable: "ADAPTER_DETECTED", records: [kept("PCM", "P0171-00", null, null)] }));
    await checked();
    fireEvent.click(key(/^Несправності/));
    expect(screen.getByText("P0171-00")).toBeVisible();
    expect(screen.queryByText("Вперше")).toBeNull();
    expect(screen.queryByText("Востаннє")).toBeNull();
    expect(screen.queryByRole("button", { name: "За пробігом" })).toBeNull();
  });

  it("that came back after a clear are asked about anew, and the old times go with the old codes", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", clear: () => ({ codesAfter: [code("P0171-00")] }), records: [kept("PCM", "P0171-00", 1_134, 34, { event: 1 })] });
    open(car);
    await checked();
    fireEvent.click(key(/^Несправності/));
    expect(screen.getByText("34 км тому")).toBeVisible();
    car.set({ records: [kept("PCM", "P0171-00", 0, 0, { event: 1 })] });
    fireEvent.click(key(/Стерти коди в 1 блоці/));
    fireEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Стерти" }));
    await waitFor(() => expect(car.asked.filter((one) => one === "records PCM")).toHaveLength(2));
    await waitFor(() => expect(document.querySelector("td[data-l='Востаннє']")).toHaveTextContent("на цьому ж пробігу150 134 км"));
    expect(screen.queryByText("34 км тому")).toBeNull();
  });

  it("none of them: what is known is said, and of how many blocks", async () => {
    open(fake({ cable: "ADAPTER_DETECTED", answers: {} }));
    await checked();
    expect(screen.getByRole("button", { name: "Звіт перевірки" })).toBeVisible();
    fireEvent.click(key("Несправності"));
    expect(screen.getByText(/У блоках, що відповіли, кодів немає\. Відповіли 3.з.5\./)).toBeVisible();
    expect(screen.queryByRole("button", { name: /Стерти/ })).toBeNull();
  });
});

describe("the network", () => {
  it("tells of the block that is chosen, and reads those behind a gateway by a button of their own", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", behind: [behind("TEL", "ANSWERED", [code("B1A11-13")])] });
    open(car);
    await checked();
    fireEvent.click(key("Модулі / мережа"));
    expect(screen.getByText("Оберіть блок на схемі, щоб побачити подробиці.")).toBeVisible();
    fireEvent.click(key(/^PCM/));
    const details = document.querySelector(".blockpanel") as HTMLElement;
    expect(within(details).getByRole("heading", { name: "PCM" })).toBeVisible();
    expect(details).toHaveTextContent("обов’язковий");
    expect(details).toHaveTextContent("відповідає, є коди");
    expect(details).toHaveTextContent("150 134 км");
    fireEvent.click(key("Прочитати ці блоки (1)"));
    expect(screen.getByRole("dialog")).toHaveTextContent("У жоден блок нічого не записується, жоден код не стирається.");
    expect(car.asked).not.toContain("consent on");
    fireEvent.click(key("Прочитати блоків: 1"));
    expect(await screen.findByText("FCDIM бачить у своїй мережі 1 із 1 блоків, відповіли 1.")).toBeVisible();
    // A code read through the gateway is listed and not cleared.
    fireEvent.click(key(/Несправності 2/));
    expect(screen.getByText("Коди блоків за шлюзом тут не стираються: стирання через шлюз поки немає.")).toBeVisible();
    expect(key("Стерти коди в 1 блоці")).toBeVisible();
  });
});

describe("a key inside a page that leads to another one (2026-12-27)", () => {
  it("is led back from by a key with the name of its page, which stands as it was left", async () => {
    open(fake({ cable: "ADAPTER_DETECTED" }));
    await checked();
    fireEvent.click(key("Повна схема →"));
    expect(atHead()).toEqual(["← Повернутися до огляду", "Поточні дані →"]);
    fireEvent.click(key(/^PCM/));
    fireEvent.click(key("До несправностей →"));
    expect(atHead()).toEqual(["← Повернутися до мережі", "Пошук причини →"]);
    fireEvent.click(key("← Повернутися до мережі"));
    // The block is still the chosen one, and the way to the overview is there as before.
    expect(within(document.querySelector(".blockpanel") as HTMLElement).getByRole("heading", { name: "PCM" })).toBeVisible();
    fireEvent.click(key("← Повернутися до огляду"));
    expect(screen.getByRole("heading", { name: "Огляд систем" })).toBeVisible();
    // By the menu, and by the keys that go in its order, the page before is the one before it in the menu.
    fireEvent.click(key(/^Несправності/));
    expect(atHead()).toEqual(["← Огляд", "Пошук причини →"]);
    fireEvent.click(key("Пошук причини →"));
    expect(atHead()).toEqual(["← Несправності", "Модулі / мережа →"]);
  });
});

describe("what could not be done", () => {
  it("says that the session could not be saved, until it is (2026-12-22)", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", keepFails: true });
    open(car);
    await checked();
    expect(await screen.findByText(/Сесію не вдалося зберегти на цьому комп’ютері/)).toBeVisible();
    car.set({ keepFails: false });
    fireEvent.click(key(/^Конфігурація/));
    await waitFor(() => expect(screen.queryByText(/Сесію не вдалося зберегти/)).toBeNull());
  });

  it("says that the past sessions could not be read, rather than that there are none (2026-12-22)", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", historyFails: true });
    open(car);
    await checked();
    fireEvent.click(key("Історія сесій"));
    // The page says it twice, in its list and under it, as it says where sessions are kept.
    expect((await screen.findAllByText(/Минулі сесії не вдалося прочитати з цього комп’ютера/)).length).toBeGreaterThan(0);
  });

  it("offers to ask again where asking for the car's number broke off (2026-12-22)", async () => {
    const car = fake({
      cable: "ADAPTER_DETECTED",
      identity: () => {
        throw new Error("the window lost the core");
      },
    });
    open(car);
    expect(await screen.findByRole("button", { name: "Спробувати ще раз" })).toBeVisible();
  });

  it("says that the codes of a block read through its gateway may be the gateway's own (2026-12-22)", async () => {
    const car = fake({
      cable: "ADAPTER_DETECTED",
      behind: [{ ...behind("TEL", "ANSWERED", [code("B1A11-13")]), partNumber: null, toldApart: false }],
    });
    open(car);
    await checked();
    fireEvent.click(key("Модулі / мережа"));
    fireEvent.click(key("Прочитати ці блоки (1)"));
    fireEvent.click(key("Прочитати блоків: 1"));
    await screen.findByText("FCDIM бачить у своїй мережі 1 із 1 блоків, відповіли 1.");
    fireEvent.click(key(/Несправності 2/));
    expect(screen.getByText(/Коди TEL могли прийти від самого шлюзу/)).toBeVisible();
  });
});

describe("the window", () => {
  it("is one language at a time", async () => {
    open(fake({ cable: "ADAPTER_DETECTED" }));
    await checked();
    fireEvent.click(key("Мова: Українська"));
    fireEvent.click(key("English"));
    expect(screen.getByRole("heading", { name: "Diagnostic session" })).toBeVisible();
    expect(screen.getByRole("heading", { name: "Discovery 4 5.0 V8" })).toBeVisible();
    const left = (document.body.textContent ?? "").match(/[а-яіїєґ]+/gi) ?? [];
    expect(left).toEqual([]);
  });

  it("shows the kilometres of every block, and the battery as the car's own monitor keeps it", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    open(car);
    await checked();
    fireEvent.click(key(/Пробіг 150 134 км · однаковий у 2 блоках/));
    expect(screen.getByRole("heading", { name: "Пам’ять авто", level: 2 })).toBeVisible();
    expect(tile("Пробіг")).toHaveTextContent(/150 134 км.*найбільше число серед блоків/);
    expect(tile("Збігаються")).toHaveTextContent("2 з 2");
    expect(tile("На панелі приладів")).toHaveTextContent("пробіг панелі приладів поки не читаємо");
    const rows = screen.getAllByRole("row").slice(1);
    expect(rows.map((row) => row.querySelector("td")?.firstChild?.textContent)).toEqual(["ABS", "PCM"]);
    fireEvent.click(within(rows[1]).getByRole("button", { name: "Деталі" }));
    expect(screen.getByText("Таке саме число зберігає ще 1 блок.")).toBeVisible();

    fireEvent.click(key("Акумулятор"));
    expect(screen.getByRole("heading", { name: "Акумулятор", level: 2 })).toBeVisible();
    expect(tile("Оцінка")).toHaveTextContent(/Добра.*у нормі: заряд, витік, вік/);
    expect(tile("Заряд")).toHaveTextContent(/81 %.*близько 57 з 70 А·год/);
    expect(tile("Витік на стоянці")).toHaveTextContent(/14 мА.*до половини заряду — 64 дні/);
    expect(tile("Вік")).toHaveTextContent(/2 р. 5 міс.*900 днів у роботі/);
    expect(screen.getByText("AGM · 70 А·год · 760 CCA")).toBeVisible();
    // The voltage at the connector stands among them, measured by the cable.
    expect(screen.getByText("Напруга на роз’ємі")).toBeVisible();
  });

  it("says of a car without a battery sensor that it has none, and grades nothing", async () => {
    // What the core gives of it: the declared type, and no value for what the module answers in the sensor's place.
    const none = { note: "this car has no battery sensor, its own configuration says: the answer is no measurement" };
    const battery = batteryRead([
      charge("PCM", "0x4028", null, none),
      charge("PCM", "0x4025", null, none),
      charge("PCM", "0x4058", "30", { parameter: "Battery Type", role: "CONFIGURATION", unit: null }),
    ]);
    open(fake({ cable: "ADAPTER_DETECTED", battery: { ...battery, sensor: false } }));
    await checked();
    fireEvent.click(key("Акумулятор"));
    for (const label of ["Оцінка", "Заряд", "Витік на стоянці", "Вік"]) {
      expect(tile(label)).toHaveTextContent(/—.*датчика акумулятора немає/);
    }
    expect(screen.getAllByText(/^У цьому авто немає датчика акумулятора/).length).toBeGreaterThan(0);
    expect(screen.getByText("номер 30")).toBeVisible();
  });

  it("does not say that the cable measures the voltage where it gave none", async () => {
    // The third tester's cable answers with the end of its scale, every time (2026-12-24).
    const battery = batteryRead([charge("PCM", "0x4058", "30", { parameter: "Battery Type", role: "CONFIGURATION", unit: null })]);
    open(fake({ cable: "ADAPTER_DETECTED", voltageState: "OFF_SCALE", battery: { ...battery, sensor: false } }));
    await checked();
    fireEvent.click(key("Акумулятор"));
    // The notice stands twice, in the panel and under it: the window's width says which one is seen.
    expect(screen.getAllByText(/^У цьому авто немає датчика акумулятора.* Кабель не виміряв напруги\.$/)).toHaveLength(2);
    expect(screen.getByText("Кабель її не виміряв.")).toBeVisible();
    expect(screen.queryByText(/міряє кабель/)).toBeNull();
  });

  it("shows the configuration in our words, and reads what the blocks say they are once the page is open", async () => {
    const car = fake({
      cable: "ADAPTER_DETECTED",
      configuration: {
        ...CONFIGURATION,
        readings: [
          setting("AUDIO_UNIT", ["Audio player", "Проигрыватель"], ["Australia", "Австралия"], {
            options: [
              { name: "NONE", textEn: "Not fitted", textRu: "Не установлен" },
              { name: "AUDIO_UNIT_OPTION", textEn: "Australia", textRu: "Австралия" },
            ],
          }),
        ],
      },
    });
    open(car);
    await checked();
    expect(car.asked.filter((what) => what.startsWith("passports"))).toEqual([]);
    fireEvent.click(key("Конфігурація"));
    expect(screen.getByRole("heading", { name: "Конфігурація і програми блоків", level: 2 })).toBeVisible();
    expect(tile("Конфігурація")).toHaveTextContent(/1\s*параметр у 1 групі/);
    fireEvent.click(within(screen.getByRole("row", { name: /Програвач/ })).getByRole("button", { name: "Деталі" }));
    expect(screen.getByText("Австралія", { selector: ".optlist li" })).toHaveClass("cur");
    expect(screen.getByText("Не встановлено", { selector: ".optlist li" })).not.toHaveClass("cur");
    // What the blocks that answered say they are, read once.
    await waitFor(() => expect(tile("Програми блоків")).toHaveTextContent(/2.*1 як у каталозі JLR · 1 відрізняється/));
    expect(car.asked.filter((what) => what.startsWith("passports"))).toEqual(["passports ABS PCM RLM"]);
    fireEvent.click(key("Програми блоків"));
    const row = screen.getByRole("row", { name: /PCM/ });
    expect(within(row).getByText("відрізняється")).toBeVisible();
    fireEvent.click(within(row).getByRole("button", { name: "Деталі" }));
    expect(screen.getByText("Прочитане відрізняється від каталогу JLR.")).toBeVisible();
    // The newer assemblies of its base, and not those of another.
    expect(screen.getByText("AH22-12A650-AC")).toBeVisible();
    fireEvent.click(key("Огляд"));
    fireEvent.click(key("Конфігурація"));
    expect(car.asked.filter((what) => what.startsWith("passports"))).toHaveLength(1);
  });

  it("reads the live values while their page is open: the engine's two speeds and tiles first, then what is added", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    open(car);
    await checked();
    fireEvent.click(key("Поточні дані"));
    expect(screen.getByRole("heading", { name: "Поточні параметри", level: 2 })).toBeVisible();
    // The engine block's own list names no speed: the standard ones of the general list, coolant and load beside.
    await waitFor(() => expect(car.asked).toContain("live PCM 0xF40C, PCM 0xF40D, PCM 0xF405, PCM 0xF404"));
    await waitFor(() => expect(screen.getByRole("img", { name: /^Частота обертання двигуна: \d[\d ]* об\/хв$/ })).toBeVisible());
    expect(screen.getByRole("img", { name: /^Швидкість автомобіля: \d+ км\/год$/ })).toBeVisible();
    const names = () =>
      within(screen.getByRole("table"))
        .getAllByRole("row")
        .slice(1)
        .map((row) => within(row).getAllByRole("cell")[0].textContent);
    expect(names()).toEqual(["Частота обертання двигуна", "Швидкість автомобіля", "Engine coolant temperature", "Calculated load value"]);
    // What the block is - its part number - is not watched; what it measures is offered.
    const list = screen.getByRole("group", { name: "Параметри блоку PCM" });
    expect(within(list).queryByText("Part number")).toBeNull();
    fireEvent.click(within(list).getByRole("checkbox", { name: /Total distance/ }));
    await waitFor(() => expect(car.asked).toContain("live PCM 0xF40C, PCM 0xF40D, PCM 0xF405, PCM 0xF404, PCM 0xDD01"));
    await waitFor(() => expect(within(screen.getByRole("table")).getByText("150 134 км")).toBeVisible());
    // Marked for the chart, a row is drawn; a state is not.
    fireEvent.click(screen.getByRole("checkbox", { name: "Графік: Частота обертання двигуна" }));
    expect(await screen.findByRole("group", { name: /^Графік за останні 60 секунд: Частота обертання двигуна$/ })).toBeVisible();
    fireEvent.click(key("Зупинити"));
    await waitFor(() => expect(car.asked).toContain("live stop"));
    expect(await screen.findByText("Зупинено")).toBeVisible();
    fireEvent.click(key("Продовжити"));
    await waitFor(() => expect(car.asked.filter((what) => what.startsWith("live PCM"))).toHaveLength(3));
    // Another page: the reading stops, and what it read stays.
    fireEvent.click(key("Огляд"));
    await waitFor(() => expect(car.asked.filter((what) => what === "live stop")).toHaveLength(2));
  });

  it("keeps the car's sessions, sets this one beside the one before it, and opens either's report", async () => {
    // The session before: the engine's code and a lamp's, the gateway's blocks not read, 1 134 km fewer.
    const earlier = {
      startedUnixMs: new Date(2026, 10, 14, 10).getTime(),
      car: null,
      answered: ["ABS", "PCM", "RLM"],
      silent: [],
      untold: [],
      behindGateway: ["TEL"],
      notRead: ["VIM"],
      codes: [
        { ecuFamily: "PCM", dtc: code("P0171-00", "08"), late: false },
        { ecuFamily: "RLM", dtc: code("B1A11-13", "09"), late: false },
      ],
      cleared: [],
      unansweredClears: [],
      checkMillivolts: 12_400,
      runningMillivolts: null,
      mileage: kilometres({ ABS: 149_000, PCM: 149_000 }).readings,
      gateways: [],
      liveRead: false,
      mayBeGateway: [],
      stopStart: null, misfire: null, gearbox: null, gears: null, fuelTrim: null, adblue: null, timingChain: null, crashRecords: null, alarmMemory: null, terrainModes: null,
      writtenBy: null,
    };
    const car = fake({ cable: "ADAPTER_DETECTED", history: { kept: true, sessions: [earlier], unreadable: 0 } });
    open(car);
    await checked();
    fireEvent.click(key("Історія сесій"));
    expect(screen.getByRole("heading", { name: "Історія сесій", level: 2 })).toBeVisible();
    await waitFor(() => expect(car.asked).toContain(`history ${VIN}`));
    await waitFor(() => expect(tile("Сесій цього авто")).toHaveTextContent(/2.*на цьому комп’ютері/));
    expect(tile("Пробіг від минулої сесії")).toHaveTextContent(/\+1 134\s?км.*від 14 листопада 2026/);
    // The lamp's code went, the engine's is still there and became active: nothing appeared.
    expect(tile("Коди від минулої сесії")).toHaveTextContent(/\+0 \/ −1.*з’явилося 0 · зникло 1 від 14 листопада 2026/);
    const rows = within(screen.getByRole("table")).getAllByRole("row").slice(1);
    expect(rows).toHaveLength(2);
    expect(within(rows[0]).getByText("ця сесія")).toBeVisible();
    expect(within(rows[1]).getByText("2 коди у 2 блоках")).toBeVisible();
    fireEvent.click(within(rows[0]).getByRole("button", { name: "Деталі" }));
    fireEvent.click(key("Порівняти з попередньою"));
    expect(screen.getByRole("heading", { name: "Що змінилося", level: 3 })).toBeVisible();
    const changes = within(screen.getByRole("table")).getAllByRole("row").slice(1).map((row) => row.textContent);
    expect(changes).toEqual([expect.stringMatching(/^PCM.*P0171-00.*змінив стан$/), expect.stringMatching(/^RLM.*B1A11-13.*зник$/)]);
    // The two side by side are a jump inside the page: the way back is at its head, as after every other (2026-12-27).
    expect(atHead()).toEqual(["← Повернутися до переліку сесій", "Пам’ять авто →", "Відкрити файл сесії · PRO"]);
    fireEvent.click(key("← Повернутися до переліку сесій"));
    expect(atHead()).toEqual(["← Конфігурація", "Пам’ять авто →", "Відкрити файл сесії · PRO"]);
    // The cross beside leads back as well, and leaves nothing to lead back to.
    fireEvent.click(key("Порівняти з попередньою"));
    fireEvent.click(key("Повернутися до переліку сесій"));
    expect(atHead()).toEqual(["← Конфігурація", "Пам’ять авто →", "Відкрити файл сесії · PRO"]);
    fireEvent.click(within(within(screen.getByRole("table")).getAllByRole("row")[2]).getByRole("button", { name: "Деталі" }));
    fireEvent.click(key("Відкрити звіт"));
    const report = screen.getByRole("dialog");
    expect(within(report).getByText(/Звіт сесії · 14 листопада 2026/)).toBeVisible();
    expect(within(report).getByText("B1A11-13")).toBeVisible();
    expect(within(report).getByText("Поки не читаємо: VIM.")).toBeVisible();
  });

  it("gives the digital model a history of its own, and keeps none of it", async () => {
    const car = fake();
    open(car);
    await onModel();
    fireEvent.click(key("Увімкнути запалювання"));
    await checked();
    fireEvent.click(key("Історія сесій"));
    expect(tile("Сесій цього авто")).toHaveTextContent(/3.*у цифровій моделі/);
    expect(screen.getAllByText("Сесії цифрової моделі не зберігаються.")[0]).toBeInTheDocument();
    expect(within(screen.getByRole("table")).getAllByRole("row").slice(1)).toHaveLength(3);
  });

  it("lists what the blocks run, after the car's maintenance first, and runs a counter under one confirmation", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    open(car);
    await checked();
    fireEvent.click(key("Тести та сервіс"));
    expect(screen.getByRole("heading", { name: "Тести та сервіс", level: 2 })).toBeVisible();
    expect(tile("Самотести")).toHaveTextContent(/1.*блок може перевірити себе/);
    // What the block's protected access stands in front of is not listed among the procedures: three resets, not five.
    expect(tile("Скидання")).toHaveTextContent(/3.*2 — навчені значення · 1 — лічильники/);
    const rows = () => within(screen.getByRole("table")).getAllByRole("row").map((row) => row.textContent);
    expect(rows()).toEqual(
      expect.arrayContaining([
        expect.stringMatching(/^—Після заміни акумулятора.*для цього авто немає/),
        // Looked for after the maintenance, it is there, and says it is not run.
        expect.stringMatching(/^PCM.*Сервісний інтервал.*Скидання сервісного інтервалу.*не запускаємо/),
        expect.stringMatching(/^PCM.*Після заміни оливи.*Скидання після заміни оливи/),
        expect.stringMatching(/^PCM.*Скидання адаптаційPRO/),
        expect.stringMatching(/^PCM.*двигун не визначено/),
      ]),
    );
    const oil = screen.getAllByRole("row").find((row) => /Після заміни оливи/.test(row.textContent ?? "")) as HTMLElement;
    fireEvent.click(within(oil).getByRole("button", { name: "Деталі" }));
    expect(screen.getByText("Після заміни оливи двигуна.")).toBeVisible();
    expect(screen.getByText("Увімкніть запалювання, двигун не заводьте.")).toBeVisible();
    fireEvent.click(key("Запустити"));
    const dialog = screen.getByRole("dialog");
    expect(within(dialog).getByText("Дія виконується на ваш власний ризик.")).toBeVisible();
    fireEvent.click(within(dialog).getByRole("button", { name: "Запустити" }));
    expect(await within(dialog).findByText("Лічильник скинуто.")).toBeVisible();
    expect(within(dialog).getByText("Знову увімкніть запалювання.")).toBeVisible();
    expect(within(dialog).getByText("Прочитайте коди цього блоку: той, що повернувся, присутній.")).toBeVisible();
    expect(car.asked.filter((what) => /consent|routine/.test(what))).toEqual(["consent on", "routine PCM 0x4013", "consent off"]);
    // The run named the link of the read the person saw (2026-12-22).
    expect(car.requests.routines.map((request) => request.link)).toEqual([1]);
    fireEvent.click(within(dialog).getByRole("button", { name: "Закрити" }));
    // A learned value is Pro, and nothing is run for it.
    const learned = screen.getAllByRole("row").find((row) => /Скидання адаптацій/.test(row.textContent ?? "")) as HTMLElement;
    fireEvent.click(within(learned).getByRole("button", { name: "Деталі" }));
    expect(screen.getByText("Ця процедура — у Pro.")).toBeVisible();
    expect(screen.queryByRole("button", { name: "Запустити" })).toBeNull();
    // Where the core does not run it, the reason is said, and nothing is offered to run.
    const service = screen.getAllByRole("row").find((row) => /Сервісний інтервал/.test(row.textContent ?? "")) as HTMLElement;
    fireEvent.click(within(service).getByRole("button", { name: "Деталі" }));
    expect(screen.getByText(/лише після відкриття захищеного доступу/)).toBeVisible();
    expect(screen.queryByRole("button", { name: "Запустити" })).toBeNull();
    // The session's history says what was done.
    fireEvent.click(key("Історія сесій"));
    expect(within(screen.getByRole("table")).getAllByRole("row")[1]).toHaveTextContent(/скидання PCM/);
  });

  it("connects the digital model on a page of its own, and says on every other that it is not the person's car (2026-12-28)", async () => {
    const car = fake();
    open(car);
    await onModel();
    // The car, its years and its engine, and what is wrong with it: all of it on the page, and no line over it says it again.
    expect(screen.getByRole("heading", { name: "Discovery 4", level: 3 })).toBeVisible();
    expect(screen.getByRole("combobox", { name: "Роки випуску" })).toHaveDisplayValue("2010–2011 · L319");
    const engines = within(screen.getByRole("combobox", { name: "Двигун" })).getAllByRole("option").map((one) => one.textContent);
    expect(engines).toHaveLength(4);
    expect(screen.queryByText(/не ваше авто/)).toBeNull();
    expect(screen.getByRole("radio", { name: "Несправності" })).toBeChecked();
    // The car has too few blocks on that line for it to be silent: that is said, and cannot be chosen.
    await waitFor(() => expect(screen.getByRole("radio", { name: /Мовчить лінія MS-CAN.*не для цього авто/ })).toBeDisabled());
    fireEvent.click(key("Наступний набір несправностей"));
    fireEvent.click(key("Увімкнути запалювання"));
    // The check is seen on the overview.
    expect(screen.getByRole("heading", { name: "Огляд систем" })).toBeVisible();
    await checked();
    fireEvent.click(key("Модулі / мережа"));
    expect(document.querySelector(".plate")).toHaveTextContent("Цифрова модель — не ваше авто · несправності №2");
    // What it is and what it is made of is a press away from every page (the owner, 2027-01-02).
    fireEvent.click(key("Що це?"));
    const told = screen.getByRole("dialog", { name: "Що таке цифрова модель" });
    expect(told).toHaveTextContent(/з тих самих даних, за якими працює зі справжнім.*Що вигаданоЛише те, що в кожного авто своє/);
    expect(told).not.toHaveTextContent("записано");
    fireEvent.click(within(told).getByRole("button", { name: "Закрити" }));
    // From any page to the model and back to that page, also with something else wrong.
    fireEvent.click(key("Змінити"));
    expect(screen.getByRole("heading", { name: "Цифрова модель", level: 2 })).toBeVisible();
    fireEvent.click(screen.getByRole("radio", { name: "Справне авто" }));
    await waitFor(() => expect(car.asked).toContain("model 0"));
    await screen.findByText("Блоки перевірено. Сторінки ліворуч відкрито.");
    fireEvent.click(key("← Повернутися до мережі"));
    expect(document.querySelector(".plate")).toHaveTextContent("справне авто");
    fireEvent.click(key("Змінити"));
    fireEvent.click(key("Від’єднати модель"));
    await waitFor(() => expect(screen.getByRole("heading", { name: "Виберіть авто" })).toBeVisible());
    // The page that was left has nothing to show any more, and says what to begin with.
    fireEvent.click(key("← Повернутися до мережі"));
    expect(screen.queryByText(/не ваше авто/)).toBeNull();
    expect(screen.getByRole("heading", { name: "Спершу зробіть це" })).toBeVisible();
  });

  it("offers what this car can show first, and what it cannot after it, each with its reason (2026-12-29)", async () => {
    open(fake());
    await onModel();
    await waitFor(() => expect(screen.getByRole("radio", { name: /Мовчить лінія MS-CAN.*не для цього авто/ })).toBeDisabled());
    const closed = within(screen.getByRole("radiogroup", { name: "Що з авто" })).getAllByRole("radio").map((one) => (one as HTMLInputElement).disabled);
    expect(new Set(closed)).toEqual(new Set([false, true]));
    expect(closed.indexOf(true)).toBeGreaterThan(closed.lastIndexOf(false));
  });

  it("does not leave the car on the cable for a digital model without a word (2026-12-28)", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    open(car);
    await checked();
    fireEvent.click(key("Цифрова модель"));
    const press = () => fireEvent.click(within(screen.getByRole("group", { name: "Каталог" })).getByRole("button", { name: "Discovery 3" }));
    press();
    const question = screen.getByRole("dialog", { name: "Перейти на цифрову модель?" });
    expect(question).toHaveTextContent(/ця сесія лишиться в його історії/);
    fireEvent.click(within(question).getByRole("button", { name: "Скасувати" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(screen.getByRole("heading", { name: "Виберіть авто" })).toBeVisible();
    expect(car.asked.filter((what) => /^model|disconnect/.test(what))).toEqual([]);
    press();
    fireEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Перейти" }));
    expect(await screen.findByRole("heading", { name: "Discovery 3" })).toBeVisible();
    await waitFor(() => expect(car.asked.filter((what) => what.startsWith("model"))).toEqual(["model 1"]));
  });

describe("a confirmation (2026-12-22)", () => {
  /** The car leaves the cable, and another of the same model, with its own number, is put on it and read. */
  const anotherCar = async (car: Fake) => {
    car.set({ millivolts: 0 });
    const dialog = screen.getByRole("dialog");
    expect(await within(dialog).findByText(/кабель виймали з авто: нічого не зроблено/)).toBeVisible();
    // Nothing in it confirms anything any more.
    expect(within(dialog).getAllByRole("button").map((button) => button.textContent)).toEqual(["Закрити"]);
    const surveys = car.asked.filter((what) => what.startsWith("survey")).length;
    car.set({ millivolts: 12_600, link: 2, identity: () => named(OTHER, DISCOVERY) });
    await waitFor(() => expect(car.asked.filter((what) => what.startsWith("survey")).length).toBe(surveys + 1));
    await checked();
  };

  it("of a clear closes when its car leaves the cable, and does nothing to the car put on after it", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    open(car);
    await checked();
    fireEvent.click(key(/Несправності 1/));
    fireEvent.click(key(/Стерти коди в 1/));
    expect(screen.getByRole("dialog", { name: "Стерти коди несправностей" })).toBeVisible();
    await anotherCar(car);
    expect(car.requests.clears).toEqual([]);
  });

  it("of a procedure closes when its car leaves the cable, and runs nothing on the car put on after it", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    open(car);
    await checked();
    fireEvent.click(key("Тести та сервіс"));
    const oil = screen.getAllByRole("row").find((row) => /Після заміни оливи/.test(row.textContent ?? "")) as HTMLElement;
    fireEvent.click(within(oil).getByRole("button", { name: "Деталі" }));
    fireEvent.click(key("Запустити"));
    expect(screen.getByRole("dialog")).toBeVisible();
    await anotherCar(car);
    expect(car.requests.routines).toEqual([]);
  });

  it("of the reading behind a gateway closes when its car leaves the cable", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    open(car);
    await checked();
    fireEvent.click(key("Модулі / мережа"));
    fireEvent.click(key(/^Прочитати ці блоки/));
    expect(screen.getByRole("dialog")).toBeVisible();
    await anotherCar(car);
    expect(car.asked.filter((what) => what.startsWith("behind"))).toEqual([]);
  });

  it("of a clear waits for the codes read again where the cable was put to the car again since they were read", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    open(car);
    await checked();
    fireEvent.click(key(/Несправності 1/));
    expect(key(/Стерти коди в 1/)).toBeVisible();
    // The cable was put to the same car again: the core's link moved, the codes were read before it.
    car.set({ link: 2 });
    fireEvent.click(await screen.findByRole("button", { name: "Прочитати коди знову" }));
    fireEvent.click(await screen.findByRole("button", { name: /Стерти коди в 1/ }));
    fireEvent.click(within(screen.getByRole("dialog", { name: "Стерти коди несправностей" })).getByRole("button", { name: "Стерти" }));
    await waitFor(() => expect(car.requests.clears).toEqual([{ ecuFamily: "PCM", link: 2 }]));
  });

  it("is offered again for a car that gives no number, back on the cable: by the plate, and on the overview by its own step", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", identity: () => named(null, null) });
    open(car);
    fireEvent.click(await screen.findByRole("button", { name: /Вибрати модель/ }));
    fireEvent.change(screen.getByRole("searchbox"), { target: { value: "disc 2011" } });
    fireEvent.click(within(screen.getByRole("group", { name: "Оберіть модель" })).getAllByRole("button")[0]);
    fireEvent.click(await screen.findByRole("button", { name: /^3,0 л · V6 · дизель/ }));
    await checked();
    car.set({ millivolts: 0 });
    expect(await screen.findByText(/Кабель не в авто/)).toBeVisible();
    const surveys = car.asked.filter((what) => what.startsWith("survey")).length;
    car.set({ millivolts: 12_600 });
    const again = () => screen.findByRole("button", { name: "Перевірити ще раз" });
    await waitFor(async () => expect(await again()).toHaveClass("primary"));
    fireEvent.click(key(/^Несправності/));
    expect((await again()).closest(".plate")).not.toBeNull();
    fireEvent.click(await again());
    await waitFor(() => expect(car.asked.filter((what) => what.startsWith("survey")).length).toBe(surveys + 1));
  });
});

  it("shows the model's years where the car's own year is not known (2026-12-22)", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", identity: () => named(null, null) });
    open(car);
    fireEvent.click(await screen.findByRole("button", { name: /Вибрати модель/ }));
    fireEvent.change(screen.getByRole("searchbox"), { target: { value: "disc 2011" } });
    fireEvent.click(within(screen.getByRole("group", { name: "Оберіть модель" })).getAllByRole("button")[0]);
    fireEvent.click(await screen.findByRole("button", { name: /^3,0 л · V6 · дизель/ }));
    await checked();
    expect(document.querySelector(".cmeta")).toHaveTextContent("2010–2011 · L319");
  });

  it("reads the codes again before a clear where the same car came back on the cable (2026-12-22)", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    open(car);
    await checked();
    fireEvent.click(key(/Несправності 1/));
    car.set({ millivolts: 0 });
    expect(await screen.findByText(/Кабель не в авто/)).toBeVisible();
    car.set({ millivolts: 12_600 });
    fireEvent.click(await screen.findByRole("button", { name: "Прочитати коди знову" }));
    fireEvent.click(await screen.findByRole("button", { name: /Стерти коди в 1/ }));
    fireEvent.click(within(screen.getByRole("dialog", { name: "Стерти коди несправностей" })).getByRole("button", { name: "Стерти" }));
    await waitFor(() => expect(car.requests.clears).toHaveLength(1));
    expect(await screen.findByText(/Коди стерто/)).toBeVisible();
  });
});

describe("the cable taken out of the car (2026-12-25)", () => {
  /** What the core is asked next is held back until it is let go. */
  const hold = (car: Fake, what: "clearCodes" | "readCodes" | "startPassports") => {
    const core = car.core as unknown as Record<string, (...all: unknown[]) => Promise<unknown>>;
    const answer = core[what];
    let go = (): void => undefined;
    const held = new Promise<void>((free) => (go = free));
    core[what] = (...all) => {
      core[what] = answer;
      const said = answer(...all);
      return held.then(() => said);
    };
    return () => act(async () => go());
  };
  const out = async (car: Fake) => {
    car.set({ millivolts: 0 });
    expect(await screen.findByText(/^Кабель не в авто: прочитане лишається/)).toBeVisible();
  };
  const twoCodes = { PCM: read("PCM", { dtcs: [code("P0171-00")] }), ABS: read("ABS", { dtcs: [code("C0030-00")] }) };

  it("leaves an open report of the past the report of its own car, whatever car is put on after it", async () => {
    const kept = {
      startedUnixMs: new Date(2026, 10, 14, 10).getTime(),
      car: null,
      answered: ["PCM"],
      silent: [],
      untold: [],
      behindGateway: [],
      notRead: [],
      codes: [{ ecuFamily: "PCM", dtc: code("P9999-00"), late: false }],
      cleared: [],
      unansweredClears: [],
      checkMillivolts: null,
      runningMillivolts: null,
      mileage: [],
      gateways: [],
      liveRead: false,
      mayBeGateway: [],
      stopStart: null, misfire: null, gearbox: null, gears: null, fuelTrim: null, adblue: null, timingChain: null, crashRecords: null, alarmMemory: null, terrainModes: null,
      writtenBy: null,
    };
    const car = fake({ cable: "ADAPTER_DETECTED", history: { kept: true, sessions: [kept], unreadable: 0 } });
    open(car);
    await checked();
    fireEvent.click(key("Історія сесій"));
    await waitFor(() => expect(within(screen.getByRole("table")).getAllByRole("row")).toHaveLength(3));
    fireEvent.click(within(within(screen.getByRole("table")).getAllByRole("row")[2]).getByRole("button", { name: "Деталі" }));
    fireEvent.click(key("Відкрити звіт"));
    const report = screen.getByRole("dialog");
    expect(report).toHaveTextContent(VIN);
    await out(car);
    car.set({ millivolts: 12_600, identity: () => named(OTHER, DISCOVERY) });
    // The other car is read to the end behind the report.
    await waitFor(() => expect(car.asked.filter((what) => what === "keep")).toHaveLength(2));
    expect(report).toHaveTextContent("P9999-00");
    expect(report).toHaveTextContent(VIN);
    expect(report).not.toHaveTextContent(OTHER);
  });

  it("does not make a clear that was answered, or may have been done, one to be made again", async () => {
    for (const [state, told] of [
      ["CLEARED", "Коди стерто в ABS, але прочитати знову не вдалося: що там тепер, невідомо. Не стерто: PCM."],
      ["UNKNOWN", "Без відповіді на стирання, і прочитати знову не вдалося: ABS. Чи стерто, невідомо. Не стерто: PCM."],
    ] as const) {
      const car = fake({ cable: "ADAPTER_DETECTED", answers: twoCodes, clear: () => ({ state, codesAfter: null }) });
      open(car);
      await checked();
      fireEvent.click(key(/Несправності 2/));
      fireEvent.click(screen.getByRole("checkbox", { name: "Вибрати блок PCM" }));
      fireEvent.click(screen.getByRole("checkbox", { name: "Вибрати блок ABS" }));
      fireEvent.click(key(/Стерти коди у вибраних блоках/));
      const go = hold(car, "clearCodes");
      fireEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Стерти" }));
      await waitFor(() => expect(car.asked).toContain("clear ABS"));
      await out(car);
      await go();
      expect(await within(screen.getByRole("dialog")).findByText(told)).toBeVisible();
      expect(car.asked.filter((what) => what.startsWith("clear"))).toEqual(["clear ABS"]);
      cleanup();
    }
  });

  it("offers no clear on the codes read before a procedure whose block was not read again after it, and offers to read them (2026-12-25)", async () => {
    for (const state of ["COMPLETED", "UNKNOWN"] as const) {
      const car = fake({ cable: "ADAPTER_DETECTED" });
      const { routine } = car.core;
      car.core.routine = async () => {
        const seen = await routine();
        return seen.state === "COMPLETED" ? { ...seen, state, codesAfter: null } : seen;
      };
      open(car);
      await checked();
      fireEvent.click(key("Тести та сервіс"));
      const selfTest = screen.getAllByRole("row").filter((row) => /Самотест блоку/.test(row.textContent ?? ""));
      fireEvent.click(within(selfTest.at(-1) as HTMLElement).getByRole("button", { name: "Деталі" }));
      fireEvent.click(key("Запустити"));
      fireEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Запустити" }));
      fireEvent.click(await within(screen.getByRole("dialog")).findByRole("button", { name: "Закрити" }));
      fireEvent.click(key(/Несправності/));
      expect(screen.queryByRole("button", { name: /Стерти коди/ })).toBeNull();
      expect(screen.getByText("Після стирання чи процедури не прочитано знову: PCM. Що там зараз, невідомо: прочитайте коди знову.")).toBeVisible();
      // Read again, they are codes to clear; the code the block held is on the list all the while.
      expect(screen.getByText("P0171-00")).toBeVisible();
      fireEvent.click(key("Прочитати коди знову"));
      expect(await screen.findByRole("button", { name: "Стерти коди в 1 блоці" })).toBeVisible();
      cleanup();
    }
  });

  it("does not call a procedure that was started one that could not be", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    open(car);
    await checked();
    fireEvent.click(key("Тести та сервіс"));
    const oil = screen.getAllByRole("row").find((row) => /Після заміни оливи/.test(row.textContent ?? "")) as HTMLElement;
    fireEvent.click(within(oil).getByRole("button", { name: "Деталі" }));
    fireEvent.click(key("Запустити"));
    // The block works on it for as long as the cable is in the car.
    const { startRoutine } = car.core;
    car.core.startRoutine = async (request) => {
      const started = await startRoutine(request);
      car.core.routine = () => Promise.resolve(started);
      return started;
    };
    fireEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Запустити" }));
    await waitFor(() => expect(car.requests.routines).toHaveLength(1));
    await out(car);
    expect(await within(screen.getByRole("dialog")).findByText(/Невідомо, чи процедура виконалась/)).toBeVisible();
    expect(screen.getByRole("dialog")).not.toHaveTextContent("спробуйте ще раз");
  });

  it("in the middle of a reading leaves nothing waiting: the codes and the blocks' numbers are read once it is back", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    open(car);
    await checked();
    fireEvent.click(key(/Несправності 1/));
    car.set({ link: 2 });
    const go = hold(car, "readCodes");
    const button = () => screen.findByRole("button", { name: "Прочитати коди знову" });
    fireEvent.click(await button());
    await out(car);
    await go();
    car.set({ millivolts: 12_600 });
    expect(await button()).toBeEnabled();
    fireEvent.click(await button());
    expect(await screen.findByRole("button", { name: /Стерти коди в 1/ })).toBeEnabled();
    const last = hold(car, "startPassports");
    fireEvent.click(key("Конфігурація"));
    fireEvent.click(screen.getByRole("button", { name: "Програми блоків" }));
    const asked = () => car.asked.filter((what) => what.startsWith("passports")).length;
    await waitFor(() => expect(asked()).toBe(1));
    await out(car);
    await last();
    expect(tile("Програми блоків")).toHaveTextContent(/не прочитано$/);
    car.set({ millivolts: 12_600 });
    expect(await screen.findByText("AH22-12A650-AB")).toBeVisible();
    expect(asked()).toBe(2);
  });

  it("offers no check of a car that is not there", async () => {
    const mute = Object.fromEntries(["ABS", "PCM", "RLM"].map((id) => [id, silent(id)]));
    const car = fake({ cable: "ADAPTER_DETECTED", identity: () => named(null, null), answers: mute });
    open(car);
    fireEvent.click(await screen.findByRole("button", { name: /Вибрати модель/ }));
    fireEvent.change(screen.getByRole("searchbox"), { target: { value: "disc 2011" } });
    fireEvent.click(within(screen.getByRole("group", { name: "Оберіть модель" })).getAllByRole("button")[0]);
    fireEvent.click(await screen.findByRole("button", { name: /^3,0 л · V6 · дизель/ }));
    expect(await screen.findByRole("button", { name: "Перевірити ще раз" })).toBeEnabled();
    await out(car);
    expect(key("Перевірити ще раз")).toBeDisabled();
  });
});

describe("what came of an operation (2026-12-22)", () => {
  const earlierWith = (more: object) => ({
    startedUnixMs: new Date(2026, 10, 14, 10).getTime(),
    car: null,
    answered: ["ABS", "PCM", "RLM"],
    silent: [],
    untold: [],
    behindGateway: [],
    notRead: [],
    codes: [{ ecuFamily: "PCM", dtc: code("P0171-00"), late: false }],
    cleared: [],
    unansweredClears: [],
    checkMillivolts: 12_400,
    runningMillivolts: null,
    mileage: kilometres({ ABS: 149_000, PCM: 149_000 }).readings,
    gateways: [],
    liveRead: false,
    mayBeGateway: [],
    stopStart: null, misfire: null, gearbox: null, gears: null, fuelTrim: null, adblue: null, timingChain: null, crashRecords: null, alarmMemory: null, terrainModes: null,
    writtenBy: null,
    ...more,
  });
  const clearUnread = async (car: Fake) => {
    open(car);
    await checked();
    fireEvent.click(key(/Несправності 1/));
    fireEvent.click(key(/Стерти коди в 1/));
    fireEvent.click(within(screen.getByRole("dialog", { name: "Стерти коди несправностей" })).getByRole("button", { name: "Стерти" }));
    expect(await screen.findByText(/прочитати знову не вдалося/)).toBeVisible();
    fireEvent.click(screen.getByRole("button", { name: "Закрити" }));
  };

  it("says its version and the day it was made, and in a report the version that read the car", async () => {
    const earlier = earlierWith({ writtenBy: "ProwlOne 1.2.27" });
    const car = fake({ cable: "ADAPTER_DETECTED", history: { kept: true, sessions: [earlier], unreadable: 0 } });
    open(car);
    expect(await screen.findByText(/^Версія \d+\.\d+\.\d+ · \d\d\.\d\d\.\d{4}$/)).toHaveTextContent(`Версія ${__APP_VERSION__} · `);
    await checked();
    fireEvent.click(key("Звіт перевірки"));
    expect(within(screen.getByRole("dialog")).getByText(`Версія програми: ProwlOne DX ${__APP_VERSION__}.`)).toBeVisible();
    fireEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Закрити" }));
    fireEvent.click(key("Історія сесій"));
    await waitFor(() => expect(tile("Сесій цього авто")).toHaveTextContent(/2/));
    fireEvent.click(within(within(screen.getByRole("table")).getAllByRole("row")[2]).getByRole("button", { name: "Деталі" }));
    fireEvent.click(key("Відкрити звіт"));
    expect(within(screen.getByRole("dialog")).getByText("Версія програми: ProwlOne 1.2.27.")).toBeVisible();
  });

  it("is not called clean in the report where the block was not read again after the clear", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", clear: () => ({ codesAfter: null }) });
    await clearUnread(car);
    fireEvent.click(key("Огляд"));
    fireEvent.click(key("Звіт перевірки"));
    const report = screen.getByRole("dialog");
    expect(within(report).getByText("Стерто коди: PCM.")).toBeVisible();
    expect(within(report).queryByText("Після повторного читання кодів не лишилося.")).toBeNull();
    expect(within(report).getByText("Після стирання не прочитано знову: PCM. Що там зараз, невідомо.")).toBeVisible();
  });

  it("is not called gone beside the session before where the block was not read again after the clear", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", clear: () => ({ codesAfter: null }), history: { kept: true, sessions: [earlierWith({})], unreadable: 0 } });
    await clearUnread(car);
    fireEvent.click(key("Історія сесій"));
    await waitFor(() => expect(tile("Сесій цього авто")).toHaveTextContent(/2/));
    expect(tile("Коди від минулої сесії")).toHaveTextContent(/зникло 0 · невідомо 1/);
    const rows = within(screen.getByRole("table")).getAllByRole("row").slice(1);
    fireEvent.click(within(rows[0]).getByRole("button", { name: "Деталі" }));
    fireEvent.click(key("Порівняти з попередньою"));
    const changes = within(screen.getByRole("table")).getAllByRole("row").slice(1).map((row) => row.textContent);
    expect(changes).toEqual([expect.stringMatching(/^PCM.*P0171-00.*стерто, повторно не прочитано$/)]);
  });

  it("says each block's own outcome where several were cleared at once, in the window and in the report", async () => {
    const car = fake({
      cable: "ADAPTER_DETECTED",
      answers: {
        PCM: read("PCM", { dtcs: [code("P0171-00")] }),
        ABS: read("ABS", { dtcs: [code("C0030-00", "50")] }),
        RLM: read("RLM", { dtcs: [code("B1A11-13", "09")] }),
      },
      clear: (id) =>
        id === "ABS"
          ? { codesAfter: null }
          : id === "RLM"
            ? { state: "REFUSED", refusal: "ConditionsNotCorrect", codesAfter: null }
            : {},
    });
    open(car);
    await checked();
    fireEvent.click(key(/Несправності 3/));
    fireEvent.click(key(/Стерти коди в 3/));
    fireEvent.click(within(screen.getByRole("dialog", { name: "Стерти коди несправностей" })).getByRole("button", { name: "Стерти" }));
    expect(
      await screen.findByText(
        "Коди стерто, блок PCM прочитано знову. У цьому блоці кодів не лишилося. Коди стерто в ABS, але прочитати знову не вдалося: що там тепер, невідомо. Не стерто: RLM.",
      ),
    ).toBeVisible();
    fireEvent.click(screen.getByRole("button", { name: "Звіт перевірки" }));
    const report = screen.getByRole("dialog");
    expect(within(report).getByText("Стерто коди: PCM, ABS.")).toBeVisible();
    expect(within(report).getByText("Після повторного читання кодів не лишилося: PCM.")).toBeVisible();
    expect(within(report).getByText("Після стирання не прочитано знову: ABS. Що там зараз, невідомо.")).toBeVisible();
    expect(within(report).queryByText("Після повторного читання кодів не лишилося.")).toBeNull();
  });

  it("says in a kept session's report that the gateway may have given a block's codes", async () => {
    const earlier = earlierWith({
      codes: [{ ecuFamily: "TEL", dtc: code("B1A11-13", "09"), late: false }],
      answered: ["ABS", "PCM", "RLM", "TEL"],
      mayBeGateway: ["TEL"],
    });
    const car = fake({ cable: "ADAPTER_DETECTED", history: { kept: true, sessions: [earlier], unreadable: 0 } });
    open(car);
    await checked();
    fireEvent.click(key("Історія сесій"));
    await waitFor(() => expect(within(screen.getByRole("table")).getAllByRole("row")).toHaveLength(3));
    fireEvent.click(within(within(screen.getByRole("table")).getAllByRole("row")[2]).getByRole("button", { name: "Деталі" }));
    fireEvent.click(key("Відкрити звіт"));
    const report = screen.getByRole("dialog");
    expect(within(report).getByText(/Коди TEL могли прийти від самого шлюзу/)).toBeVisible();
  });

  it("says in this session's report that the gateway may have given a block's codes", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED", behind: [{ ...behind("TEL", "ANSWERED", [code("B1A11-13", "09")]), toldApart: false }] });
    open(car);
    await checked();
    fireEvent.click(key("Модулі / мережа"));
    fireEvent.click(key(/^Прочитати ці блоки/));
    fireEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name: /^Прочитати блоків/ }));
    await waitFor(() => expect(car.asked).toContain("behind?"));
    fireEvent.click(key("Історія сесій"));
    fireEvent.click(within(within(screen.getByRole("table")).getAllByRole("row")[1]).getByRole("button", { name: "Деталі" }));
    fireEvent.click(key("Відкрити звіт"));
    const report = await screen.findByRole("dialog");
    expect(within(report).getByText(/Коди TEL могли прийти від самого шлюзу/)).toBeVisible();
  });

  it("compares the kilometres in the same unit only, with the sign of the difference once", async () => {
    const back = earlierWith({ mileage: kilometres({ ABS: 160_000, PCM: 160_000 }).readings });
    const car = fake({ cable: "ADAPTER_DETECTED", history: { kept: true, sessions: [back], unreadable: 0 } });
    open(car);
    await checked();
    fireEvent.click(key("Історія сесій"));
    await waitFor(() => expect(tile("Сесій цього авто")).toHaveTextContent(/2/));
    expect(tile("Пробіг від минулої сесії")).toHaveTextContent(/−9 866\s?км/);
    expect(tile("Пробіг від минулої сесії")).not.toHaveTextContent(/\+-/);
  });

  it("says no change of the kilometres as no change, and compares none kept without their unit", async () => {
    const same = earlierWith({ mileage: kilometres({ ABS: 150_134, PCM: 150_134 }).readings });
    const car = fake({ cable: "ADAPTER_DETECTED", history: { kept: true, sessions: [same], unreadable: 0 } });
    open(car);
    await checked();
    fireEvent.click(key("Історія сесій"));
    await waitFor(() => expect(tile("Сесій цього авто")).toHaveTextContent(/2/));
    expect(tile("Пробіг від минулої сесії")).toHaveTextContent(/^Пробіг від минулої сесії0\s?км/);
    cleanup();
    const unitless = kilometres({ ABS: 149_000, PCM: 149_000 }).readings.map((one) => ({ ...one, unit: null }));
    const old = fake({ cable: "ADAPTER_DETECTED", history: { kept: true, sessions: [earlierWith({ mileage: unitless })], unreadable: 0 } });
    open(old);
    await checked();
    fireEvent.click(key("Історія сесій"));
    await waitFor(() => expect(tile("Сесій цього авто")).toHaveTextContent(/2/));
    expect(tile("Пробіг від минулої сесії")).toHaveTextContent(/одиниці пробігу не відомі/);
  });

  it("does not take miles from kilometres", async () => {
    const miles = kilometres({ ABS: 92_000, PCM: 92_000 }).readings.map((one) => ({ ...one, unit: "miles" }));
    const car = fake({ cable: "ADAPTER_DETECTED", history: { kept: true, sessions: [earlierWith({ mileage: miles })], unreadable: 0 } });
    open(car);
    await checked();
    fireEvent.click(key("Історія сесій"));
    await waitFor(() => expect(tile("Сесій цього авто")).toHaveTextContent(/2/));
    expect(tile("Пробіг від минулої сесії")).not.toHaveTextContent(/58 134/);
    expect(tile("Пробіг від минулої сесії")).toHaveTextContent(/в інших одиницях/);
  });

  it("does not call a session's refused block one with no codes", async () => {
    const earlier = earlierWith({ answered: [], untold: ["PCM"], codes: [] });
    const car = fake({ cable: "ADAPTER_DETECTED", history: { kept: true, sessions: [earlier], unreadable: 0 } });
    open(car);
    await checked();
    fireEvent.click(key("Історія сесій"));
    await waitFor(() => expect(within(screen.getByRole("table")).getAllByRole("row")).toHaveLength(3));
    fireEvent.click(within(within(screen.getByRole("table")).getAllByRole("row")[2]).getByRole("button", { name: "Деталі" }));
    fireEvent.click(key("Відкрити звіт"));
    const report = screen.getByRole("dialog");
    expect(within(report).queryByText(/кодів немає/)).toBeNull();
    expect(within(report).getByText("Жоден блок не дав своїх кодів: відмовили 1.")).toBeVisible();
  });
});

describe("the session's file (2026-12-26)", () => {
  const FILE = String.raw`C:\Downloads\prowlone-session-1.json`;

  it("is saved from the report, which stands beside the way to the codes, and is said to hold the VIN", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    open(car);
    await checked();
    expect(key("До кодів несправностей →")).toHaveClass("primary");
    fireEvent.click(key("Звіт перевірки"));
    const report = within(screen.getByRole("dialog"));
    // The choice cancelled: nothing was saved and nothing is said.
    fireEvent.click(report.getByRole("button", { name: "Зберегти файл сесії" }));
    await waitFor(() => expect(car.asked).toContain("save Файл сесії ProwlOne"));
    expect(report.queryByRole("status")).toBeNull();
    car.set({ savedAt: FILE });
    fireEvent.click(report.getByRole("button", { name: "Зберегти файл сесії" }));
    expect(await report.findByRole("status")).toHaveTextContent(`Збережено: ${FILE} У файлі є VIN авто, якщо авто його назвало.`);
    car.set({ saveFails: true });
    fireEvent.click(report.getByRole("button", { name: "Зберегти файл сесії" }));
    await waitFor(() => expect(report.getByRole("status")).toHaveTextContent(/^Файл не вдалося зберегти/));
  });

  it("is saved where the car does not answer, and where the data have no such car: we need it there most", async () => {
    for (const number of [null, VIN]) {
      open(fake({ cable: "ADAPTER_DETECTED", identity: () => named(number, null), savedAt: FILE }));
      fireEvent.click(await screen.findByRole("button", { name: "Зберегти файл сесії" }));
      expect(await screen.findByText(/^Збережено: .*json/)).toBeVisible();
      cleanup();
    }
  });

  it("is not offered for the digital model, nor in the report of an earlier session", async () => {
    const car = fake({
      cable: "ADAPTER_DETECTED",
      history: {
        kept: true,
        sessions: [
          {
            startedUnixMs: new Date(2026, 10, 14, 10).getTime(),
            car: null,
            answered: ["ABS", "PCM", "RLM"],
            silent: [],
            untold: [],
            behindGateway: [],
            notRead: [],
            codes: [],
            cleared: [],
            unansweredClears: [],
            checkMillivolts: null,
            runningMillivolts: null,
            mileage: [],
            gateways: [],
            liveRead: false,
            mayBeGateway: [],
            stopStart: null, misfire: null, gearbox: null, gears: null, fuelTrim: null, adblue: null, timingChain: null, crashRecords: null, alarmMemory: null, terrainModes: null,
            writtenBy: null,
          },
        ],
        unreadable: 0,
      },
    });
    open(car);
    await checked();
    fireEvent.click(key("Історія сесій"));
    await waitFor(() => expect(within(screen.getByRole("table")).getAllByRole("row")).toHaveLength(3));
    fireEvent.click(within(within(screen.getByRole("table")).getAllByRole("row")[2]).getByRole("button", { name: "Деталі" }));
    fireEvent.click(key("Відкрити звіт"));
    expect(within(screen.getByRole("dialog")).queryByRole("button", { name: "Зберегти файл сесії" })).toBeNull();
    cleanup();
    open(fake());
    await onModel();
    fireEvent.click(key("Огляд"));
    expect(screen.queryByRole("button", { name: "Зберегти файл сесії" })).toBeNull();
    fireEvent.click(key("Увімкнути запалювання"));
    await checked();
    fireEvent.click(key("Звіт перевірки"));
    expect(within(screen.getByRole("dialog")).queryByRole("button", { name: "Зберегти файл сесії" })).toBeNull();
  });
});

describe("the check made again (2026-12-26)", () => {
  it("is offered after a good one too, and begins with the car's number", async () => {
    const car = fake({ cable: "ADAPTER_DETECTED" });
    open(car);
    await checked();
    const sessions = () => car.asked.filter((one) => one === "new session").length;
    const before = sessions();
    fireEvent.click(key("Перевірити ще раз"));
    await waitFor(() => expect(sessions()).toBe(before + 1));
    await checked();
    expect(key("Перевірити ще раз")).toHaveClass("secondary");
  });
});
