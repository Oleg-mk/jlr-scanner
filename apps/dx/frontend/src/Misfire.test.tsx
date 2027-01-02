import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";
import { App } from "./App";
import type { FaultCausesRequest, KeptSession, MisfireSnapshot, MisfireVerdict } from "./contracts.generated";
import { keptMisfire } from "./course";
import { endOfMisfire, orderOf, tilesOf } from "./misfireView";
import { PAGES, type PageId } from "./pages";
import { CarSession, type Pace } from "./session";
import { advice, causes, code, complaint, cylinder, eight, fake, line, misfires, read, type Fake } from "./test/fake";
import { setLanguage } from "./words";

/** «Пропуски запалювання» (ADR-0056; the owner's «Так, будуй» of 2026-12-28): which cylinder misfires, by the engine's own counts. */
const QUICK: Pace = { watch: 5, follow: 1, askAgain: 5, askFor: 20, volts: 5, restart: 1 };
let session: CarSession;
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
/** The engine's checks are views of one page (2027-01-02): the name of the open one, and the key of each. */
const view = () => document.querySelector(".split .panelhead h3")?.textContent;
const tab = (name: RegExp) => within(screen.getByRole("group", { name: "Перевірки двигуна" })).getByRole("button", { name });
const plain = (text: string | null | undefined) => (text ?? "").replaceAll("\u00a0", " ");
/** The figures as they stand beside the engine: "Циліндр 6: 214 | у середньому 57 | пропускає". */
const figures = () =>
  [...document.querySelectorAll(".mffig")].map((one) => ["strong", "small", ".spmark"].map((part) => plain(one.querySelector(part)?.textContent)).join(" | "));
const tiles = () => [...document.querySelectorAll(".stats > .stat")].map((one) => plain(["div", "small", "strong"].map((part) => one.querySelector(part)?.textContent).join(" | ")));
const said = () => plain(document.querySelector(".spdo")?.textContent);
const heads = () => [...document.querySelectorAll(".headbtns button")].map((one) => one.textContent);
/** The sixth misfires; the third has done so once. */
const SIXTH = eight(cylinder(3, 1), cylinder(6, 214, 57, { grown: 38 }));
const over = (more: Partial<MisfireSnapshot>): MisfireSnapshot => misfires({ state: "FINISHED", verdict: "ENDED", ...more });
/** What the quarter says, in one line, without a car to ask. */
const told = (check: MisfireSnapshot | "failed" | null, about: Partial<Parameters<typeof orderOf>[1]> = {}) => {
  const { big, text, facts, todo, foot } = orderOf(check, { held: [], causes: [], isKept: false, ...about });
  return plain([big, text, ...facts.map((one) => one.join(": ")), ...todo.map((one) => [one.title, one.text].filter(Boolean).join(": ")), foot].filter(Boolean).join(" | "));
};

beforeEach(() => {
  window.localStorage.clear();
  act(() => setLanguage("uk"));
});

describe("which cylinder misfires (ADR-0056)", () => {
  it("is closed for an engine that has no such check, and says so", async () => {
    await checked({
      stopStartOffer: () => "NO_CHECK",
      misfireOffer: () => "NO_CHECK",
      gearboxOffer: () => "NO_CHECK",
      answers: { PCM: read("PCM", { dtcs: [code("P0306-00")] }) },
    });
    // A code of misfires does not lead to it.
    fireEvent.click(menu("faults"));
    expect(screen.getByText("P0306-00 in English").closest("button")).toBeNull();
    // The page opens with the first check this engine has; the key of this one has the menu's lock.
    fireEvent.click(menu("engine"));
    expect([title(), view()]).toEqual(["Двигун", "Паливна суміш"]);
    fireEvent.click(tab(/^Пропуски\s*ще закрита$/));
    const told = within(screen.getByRole("dialog"));
    expect(told.getByRole("heading")).toHaveTextContent("Для цього двигуна такої перевірки немає");
    expect(told.getByText(/лише бензинові двигуни/)).toBeVisible();
    fireEvent.click(told.getByRole("button", { name: "Закрити" }));
    expect(view()).toBe("Паливна суміш");
  });

  it("is reached past the page before it where the car has no such check", async () => {
    await checked({ stopStartOffer: () => "NO_CHECK" });
    fireEvent.click(menu("battery"));
    fireEvent.click(key("Двигун →"));
    expect([title(), view()]).toEqual(["Двигун", "Пропуски запалювання"]);
    // The key back passes over the closed page as well.
    expect(heads()).toEqual(["← Акумулятор", "Коробка передач →"]);
  });

  it("is one key from a code that speaks of misfires, of one cylinder or of none by name, and the way back is to that code", async () => {
    await checked({ answers: { PCM: read("PCM", { dtcs: [code("P0306-00"), code("P1315-00"), code("P0171-00")] }) } });
    fireEvent.click(menu("faults"));
    const row = (name: string) => screen.getByText(new RegExp(`^${name} in English`)).closest("button") as HTMLElement;
    const beside = () => within(document.querySelector(".lvlook") as HTMLElement);
    fireEvent.click(row("P1315-00"));
    expect(beside().getByRole("button")).toHaveTextContent("Пропуски запалювання");
    fireEvent.click(row("P0306-00"));
    expect(beside().getByRole("heading")).toHaveTextContent("Перевірка до коду");
    // A code of something else has nothing to open here.
    expect(screen.getByText("P0171-00").closest("tr")?.querySelector("button")).toBeNull();
    fireEvent.click(beside().getByRole("button"));
    expect(view()).toBe("Пропуски запалювання");
    await waitFor(() => expect(figures()).toHaveLength(8));
    fireEvent.click(key("← Повернутися до несправностей"));
    expect(row("P0306-00")).toHaveAttribute("aria-expanded", "true");
  });

  it("shows each cylinder where it stands and says which one misfires, what may be behind it and which code tells of it", async () => {
    const asked: FaultCausesRequest[] = [];
    const car = await checked({
      answers: { PCM: read("PCM", { dtcs: [code("P0306-00"), code("P0171-00")] }) },
      misfire: misfires({ cylinders: SIXTH }),
      faultCauses: (request) => {
        asked.push(request);
        return { codes: request.codes.map((one) => (one.code === "P0306-00" ? [line("Несправна котушка", "Faulty coil", "Неисправная катушка")] : [])) };
      },
    });
    fireEvent.click(menu("engine"));
    await waitFor(() => expect(figures()).toHaveLength(8));
    // The left bank from the rear of the car to its front, then the right one.
    expect(figures()).toEqual([
      "Циліндр 4: 0 | у середньому 0 | не пропускає",
      "Циліндр 3: 1 | у середньому 0 | не пропускає",
      "Циліндр 2: 0 | у середньому 0 | не пропускає",
      "Циліндр 1: 0 | у середньому 0 | не пропускає",
      "Циліндр 8: 0 | у середньому 0 | не пропускає",
      "Циліндр 7: 0 | у середньому 0 | не пропускає",
      "Циліндр 6: 214 | у середньому 57 | пропускає",
      "Циліндр 5: 0 | у середньому 0 | не пропускає",
    ]);
    expect(tiles()).toEqual([
      "Оберти | двигун працює | 712 об/хв",
      "Двигун | охолодна рідина | 88 °C",
      "Швидкість | авто стоїть | 0 км/год",
      "Навантаження | на двигун | 24 %",
    ]);
    await waitFor(() => expect(said()).toContain("Несправна котушка"));
    expect(said()).toBe(
      "ПідсумокЗупинитиЦиліндр 6Пропускає запалювання: 214 разів від запуску двигуна. В інших щонайбільше 1.За час перевірки+38Можливі причиниНесправна котушкаБлок двигуна записав код P0306.Несправності",
    );
    // The causes of the car's codes had been asked for already.
    expect(asked.flatMap((one) => one.codes.map(({ ecuFamily, code: name }) => `${ecuFamily} ${name}`)).filter((one) => one === "PCM P0306-00")).toHaveLength(1);
    fireEvent.click(key("Несправності"));
    expect(title()).toBe("Коди несправностей");
    // Leaving the page ends the check, and coming back begins it anew.
    await waitFor(() => expect(car.asked).toContain("misfires stop"));
    fireEvent.click(key("← Повернутися до пропусків запалювання"));
    await waitFor(() => expect(car.asked.filter((one) => one === "misfires")).toHaveLength(2));
  });

  // An engine of before 2010 says itself which cylinders it counts (2026-12-29, the owner: «Так, додаємо»).
  it("lists the cylinders by their numbers where nothing says how they stand, and draws no engine", async () => {
    await checked({ misfire: misfires({ cylinders: SIXTH, rows: [] }) });
    fireEvent.click(menu("engine"));
    await waitFor(() => expect(document.querySelectorAll(".mflist li")).toHaveLength(8));
    const rows = [...document.querySelectorAll(".mflist li")].map((row) => plain([...row.querySelectorAll(".sr, strong, small")].map((part) => part.textContent?.trim()).join(" ")));
    expect(rows[5]).toBe("Циліндр 6 Від запуску двигуна: 214 У середньому за десять запусків: 57 пропускає");
    expect(rows[6]).toBe("Циліндр 7 Від запуску двигуна: 0 У середньому за десять запусків: 0 не пропускає");
    // The bar of the one that misfires most is whole, and a stray one is a speck beside it.
    const bars = [...document.querySelectorAll<HTMLElement>(".mflist .fill")].map((bar) => bar.style.width);
    expect([bars[10], bars[11]]).toEqual(["100%", "100%"]);
    expect(parseFloat(bars[4])).toBeLessThan(1);
    const panel = document.querySelector(".mfpanel")?.textContent;
    expect(panel).toContain("Де стоїть кожен циліндр, для цього двигуна невідомо.");
    expect(document.querySelector(".mfengine, .mfplan")).toBeNull();
    expect(said()).toContain("Циліндр 6");
  });

  it("asks what may be behind a cylinder no code tells of yet, and ends and begins at the person's word", async () => {
    const asked: string[] = [];
    const car = await checked({
      misfire: misfires({ cylinders: eight(cylinder(2, 40)) }),
      faultCauses: ({ codes }) => {
        asked.push(...codes.map((one) => one.code));
        return { codes: codes.map(() => []) };
      },
    });
    fireEvent.click(menu("engine"));
    await waitFor(() => expect(asked).toContain("P0302-00"));
    const volts = () => car.asked.filter((one) => one === "voltage").length;
    const before = volts();
    fireEvent.click(key("Зупинити"));
    await waitFor(() => expect(key("Повторити")).toBeEnabled());
    expect(said()).toContain("Циліндр 2");
    expect(volts()).toBe(before);
    fireEvent.click(key("Повторити"));
    await waitFor(() => expect(key("Зупинити")).toBeVisible());
  });

  it("keeps what was counted when the car goes silent, and says that those are the last figures", async () => {
    const car = await checked({ misfire: misfires({ cylinders: SIXTH }) });
    fireEvent.click(menu("engine"));
    await waitFor(() => expect(said()).toContain("Циліндр 6"));
    car.set({ cable: "NO_ADAPTER" });
    await waitFor(() => expect(said()).toContain("Авто перестало відповідати: це останні числа."));
    expect(said()).toContain("Циліндр 6");
    expect(key("Повторити")).toBeDisabled();
  });

  it("is told of in the session's history and in its report", async () => {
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
      misfire: { cylinders: eight() },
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
    await checked({ history: { kept: true, sessions: [earlier], unreadable: 0 }, misfire: over({ cylinders: SIXTH }) });
    fireEvent.click(menu("engine"));
    await waitFor(() => expect(said()).toContain("Підсумок збережено в історії сесій."));
    fireEvent.click(menu("sessions"));
    await waitFor(() => expect(document.querySelectorAll("tbody tr").length).toBeGreaterThan(1));
    const details = screen.getAllByRole("button", { name: /Деталі/ });
    fireEvent.click(details[0]);
    expect(plain(document.querySelector(".split > .panel:last-child")?.textContent)).toContain("Пропуски запалюванняциліндр 6 — 214 разів, у середньому 57");
    fireEvent.click(details[1]);
    expect(plain(document.querySelector(".split > .panel:last-child")?.textContent)).toContain("Пропуски запалюваннянемає");
    fireEvent.click(menu("overview"));
    fireEvent.click(screen.getAllByRole("button", { name: /Звіт/ })[0]);
    expect(plain(screen.getByRole("dialog").textContent)).toContain("Пропуски запалювання: циліндр 6 — 214 разів, у середньому 57.");
  });

  it("keeps how a check ended when the one after it is only broken off", async () => {
    const car = await checked({ misfire: over({ cylinders: SIXTH }) });
    fireEvent.click(menu("engine"));
    await waitFor(() => expect(said()).toContain("Циліндр 6"));
    car.set({ misfire: misfires({ cylinders: eight().map((one) => cylinder(one.number, null, null)) }) });
    fireEvent.click(key("Повторити"));
    await waitFor(() => expect(said()).toContain("Зчитую лічильники кожного циліндра."));
    fireEvent.click(menu("sessions"));
    fireEvent.click((await screen.findAllByRole("button", { name: /Деталі/ }))[0]);
    expect(plain(document.querySelector(".split > .panel:last-child")?.textContent)).toContain("Пропуски запалюванняциліндр 6 — 214 разів, у середньому 57");
  });

  it("keeps how a check ended when the one after it has counted nothing", () => {
    const earlier = { cylinders: SIXTH };
    expect(keptMisfire(over({ verdict: "NOT_COUNTED", cylinders: [], rows: [] }), earlier)).toBe(earlier);
  });

  it("is opened from the complaint SDD sends here with", async () => {
    await checked({
      complaints: () => ({ groups: [{ title: line("Двигун", "Engine", "Двигатель"), complaints: [complaint("11", line("Троїть", "Misfires", "Троит"), [0])] }] }),
      causes: () => causes([advice("CHECK", "NEXT", { title: line("Пропуски запалювання: визначення циліндра", "Which cylinder", "Какой цилиндр"), page: "MISFIRE" })]),
    });
    fireEvent.click(menu("cause"));
    fireEvent.click(await screen.findByLabelText("Троїть"));
    fireEvent.click(await screen.findByRole("button", { name: "Відкрити" }));
    expect(view()).toBe("Пропуски запалювання");
    expect(heads()[0]).toBe("← Повернутися до пошуку причини");
  });
});

describe("what is said of the counts", () => {
  it("tells one that misfires from a few stray ones, and both from none", () => {
    expect(told(misfires())).toBe(
      "Пропусків немає | Жоден циліндр не пропускав ні від запуску двигуна, ні в середньому за десять запусків. | За час перевірки: 0 | Троїть лише на ходу?: Проїдьте вдвох: ноутбук тримає пасажир. Сторінка рахує й на ходу.",
    );
    expect(told(misfires({ cylinders: eight(cylinder(4, 2, 0, { grown: 1 })) }))).toContain(
      "Лише поодинокі пропуски | Таке буває і в справного двигуна. Від запуску: циліндр 4 — 2 рази. | За час перевірки: +1",
    );
    expect(told(misfires({ cylinders: eight(cylinder(6, 5)) }))).toContain("Циліндр 6 | Пропускає запалювання: 5 разів від запуску двигуна. В інших пропусків немає.");
    expect(told(misfires({ cylinders: eight(cylinder(6, 0, 57)) }))).toContain(
      "Циліндр 6 | У середньому за десять запусків пропускав 57 разів, а від останнього запуску 0.",
    );
    expect(told(misfires({ cylinders: eight(cylinder(2, 40), cylinder(6, 214, 57)) }))).toContain(
      "Циліндри 2 і 6 | Пропускають запалювання. Найбільше циліндр 6: 214 разів від запуску двигуна.",
    );
    expect(told(misfires({ cylinders: eight().map((one) => cylinder(one.number, 9 + one.number)) }))).toContain("Усі циліндри | Пропускають");
  });

  it("says that there are none once every cylinder has been counted, and not of those read so far", () => {
    const half = eight(...[5, 6, 7, 8].map((number) => cylinder(number, null, null)));
    expect(told(misfires({ cylinders: half }))).toBe("Зчитую лічильники кожного циліндра.");
    expect(told(over({ cylinders: half }), { isKept: true })).toBe("Перевірку зупинено | Натисніть «Повторити», щоб почати її знову.");
    expect(endOfMisfire({ cylinders: half })).toBeNull();
    // One that misfires is told all the same, and nothing is said of those that were not reached.
    const found = half.map((one) => (one.number === 2 ? cylinder(2, 40) : one));
    expect(told(over({ cylinders: found }))).toBe("Циліндр 2 | Пропускає запалювання: 40 разів від запуску двигуна. | За час перевірки: 0 | Зчитано не всі циліндри.");
    expect(plain(endOfMisfire({ cylinders: found }))).toBe("циліндр 2 — 40 разів, у середньому 0");
  });

  it("does not take a block that does not tell for now for one that keeps no counts", () => {
    const waits = { refusesForNow: true, engineSpeed: null, cylinders: eight().map((one) => cylinder(one.number, null, null)) };
    expect(told(misfires(waits))).toBe(
      "Заведіть двигун | Блок двигуна відповідає, але лічильників поки не віддає: так буває, коли запалювання увімкнене не повністю. Щойно двигун запрацює, числа з’являться самі.",
    );
    expect(told(misfires({ ...waits, engineSpeed: 712 }))).toBe("Лічильників поки немає | Блок двигуна відповідає, але лічильників ще не віддає. DX питає далі.");
  });

  it("says of an engine that stands whose figures these are, and asks to start it", () => {
    const still = { engineSpeed: 0, load: 0 };
    expect(told(misfires(still))).toBe("Заведіть двигун | Поки двигун стоїть, тут числа останньої поїздки. Пропусків у ній не було. | За час перевірки: 0");
    expect(told(misfires({ ...still, cylinders: SIXTH }), { causes: ["Несправна котушка"] })).toBe(
      "Циліндр 6 | За останню поїздку пропустив запалювання 214 разів. В інших щонайбільше 1. | За час перевірки: +38 | Заведіть двигун: Так буде видно, чи є пропуски й зараз. | Можливі причини",
    );
    expect(tilesOf(misfires(still))[0]).toEqual({ title: "Оберти", words: "двигун стоїть", figure: "0\u00a0об/хв" });
  });

  it("does not say there are none where the block has not finished its own check, or keeps no count of a cylinder", () => {
    const silent = eight(cylinder(3, null, null, { mark: "SILENT" }));
    const line = told(misfires({ cylinders: silent, watchComplete: false }));
    expect(line).toContain("Про циліндр 3 блок двигуна не каже. Блок двигуна ще не закінчив власної перевірки запалювання, тож пропусків може бути більше.");
    expect(told(over({ verdict: "NOT_COUNTED", cylinders: [] }))).toContain("Лічильників немає");
    expect(told(over({ verdict: "NO_ANSWER", cylinders: eight().map((one) => cylinder(one.number, null, null)) }))).toBe(
      "Авто не відповідає | Перевірте кабель і запалювання, тоді повторіть.",
    );
    // An engine that was to say which it counts, and has not said a word: the cable, or it has no such counts.
    expect(told(over({ verdict: "NO_ANSWER", cylinders: [], rows: [] }))).toBe(
      "Двигун не відповів | Перевірте кабель і запалювання, тоді повторіть. Якщо з ними все гаразд, цей двигун не показує пропусків за циліндрами.",
    );
    // What was not read is not said to be silent: such an engine has answered, and only one that has not is.
    const revs = (verdict: MisfireVerdict) => tilesOf(over({ verdict, cylinders: [], rows: [], engineSpeed: null }))[0].words;
    expect([revs("NOT_COUNTED"), revs("ENDED"), revs("NO_ANSWER")]).toEqual(["не зчитано", "не зчитано", "не відповідає"]);
    expect(told("failed")).toContain("Перевірка не почалася");
    expect(told(null)).toBe("Зчитую лічильники кожного циліндра.");
  });

  it("is said in one language at a time", () => {
    act(() => setLanguage("en"));
    expect(told(misfires({ cylinders: SIXTH }), { held: ["P0300", "P0306"] })).toBe(
      "Cylinder 6 | It misfires: 214 times since the engine was started. In the others 1 at most. | During the check: +38 | The engine’s module has stored the codes P0300 and P0306.",
    );
    expect(endOfMisfire({ cylinders: SIXTH })).toBe("cylinder 6 — 214\u00a0times, 57 on average");
    act(() => setLanguage("ru"));
    expect(told(misfires({ cylinders: SIXTH }))).toContain("Цилиндр 6 | Пропускает зажигание: 214 раз с запуска двигателя. В остальных не больше 1.");
    expect(endOfMisfire({ cylinders: eight() })).toBe("нет");
  });
});
