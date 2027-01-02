import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";
import { App } from "./App";
import { buyingOf } from "./buyingView";
import type { TerrainModes, TerrainModesSnapshot } from "./contracts.generated";
import type { Gone } from "./mileageTable";
import { canShow, ERASED_COUNTERS, isFaults, ROUGH_GROUND, troubleOf, type Model, type Shows } from "./model";
import { PAGES, type PageId } from "./pages";
import { CarSession, type Pace } from "./session";
import { endOfTerrain, factsOfTerrain, figuresOfTerrain, orderOfTerrain, terrainForBuyer, tilesOfTerrain, timeText, wayOf } from "./terrainView";
import { block, BLOCKS, driven, fake, kilometres, pastTold, read, terrainTold, type Fake } from "./test/fake";
import { viewOf } from "./view";
import { setLanguage } from "./words";

/** «Бездоріжжя», the fourth view of «Пам’ять авто» (ADR-0068; the owner's «Так, будуємо» of 2027-01-02). */
const QUICK: Pace = { watch: 5, follow: 1, askAgain: 5, askFor: 20, volts: 5, restart: 1 };
const CAR = [...BLOCKS, block("IPC"), block("TCM"), block("RCM")];
const answers = Object.fromEntries(["ABS", "PCM", "IPC", "TCM", "RCM"].map((id) => [id, read(id)]));
let session: CarSession;
const checked = async (more: Parameters<typeof fake>[0] = {}): Promise<Fake> => {
  const mileage = kilometres({ IPC: 118_000, TCM: 118_000, ABS: 118_000 });
  const car = fake({ cable: "ADAPTER_DETECTED", blocks: CAR, answers, mileage, terrainOffer: () => "READY", ...more });
  session = new CarSession(car.core, QUICK);
  render(<App session={session} />);
  await screen.findByText(/прочитано \d+/);
  return car;
};
const opened = async (more: Parameters<typeof fake>[0] = {}): Promise<Fake> => {
  const car = await checked(more);
  fireEvent.click(menu("mileage"));
  fireEvent.click(key("Бездоріжжя"));
  return car;
};
const key = (name: string | RegExp) => screen.getByRole("button", { name });
const menu = (id: PageId) => [...document.querySelectorAll<HTMLElement>(".nav button")][PAGES.findIndex((page) => page.id === id)];
const plain = (text: string | null | undefined) => (text ?? "").replaceAll("\u00a0", " ");
const texts = (of: string, ...parts: string[]) => [...document.querySelectorAll(of)].map((one) => plain(parts.length === 0 ? one.textContent : parts.map((part) => one.querySelector(part)?.textContent).join(" | ")));
const said = () => plain(document.querySelector(".spdo")?.textContent);
const views = () => [...document.querySelectorAll(".views button")].map((one) => `${one.textContent}${one.getAttribute("aria-pressed") === "true" ? " *" : ""}`);
const tiles = () => texts(".stats > .stat", "div", "strong", "small");
const names = () => texts(".trnames li", "span", "b", "small");
const columns = () => texts(".trcol b");
const grounds = () => texts(".trlabels li");
const facts = () => texts(".crpanel .gbfacts p");
const asked = (car: Fake) => car.asked.filter((what) => what === "terrain").length;

const ROADS = [driven("GRASS_GRAVEL_SNOW", 0, 0), driven("MUD_RUTS", 0, 0), driven("SAND", 0, 0), driven("ROCK_CRAWL", 0, 0)];
/** The four cars of the drawing. */
const ROUGH = terrainTold({
  modes: [driven("STANDARD", 114_320, 2790), driven("GRASS_GRAVEL_SNOW", 2480, 76), driven("MUD_RUTS", 640, 53.3), driven("SAND", 90, 5), driven("ROCK_CRAWL", 130, 21.7)],
});
const DYNAMIC = terrainTold({ modes: [driven("STANDARD", 112_900, 2760), driven("DYNAMIC", 4820, 78), ...ROADS] });
const ANEW = terrainTold({
  modes: [driven("STANDARD", 11_900, 300), driven("GRASS_GRAVEL_SNOW", 310, 9.4), driven("MUD_RUTS", 190, 15.2), driven("SAND", 0, 0), driven("ROCK_CRAWL", 0, 0)],
});
const MORE = terrainTold({
  modes: [driven("STANDARD", 161_200, 3930), driven("GRASS_GRAVEL_SNOW", 2950, 88), driven("MUD_RUTS", 710, 57), driven("SAND", 0, 0), driven("ROCK_CRAWL", 40, 6.5)],
});
const PANEL: Gone = { value: 118_000, unit: "km", isPanel: true };
/** What the quarter says, in one line, without a car to ask. */
const told = (seen: TerrainModesSnapshot | "failed" | null, gone: Gone | null = PANEL) => {
  const { big, text, todo } = orderOfTerrain(seen, gone, false);
  return plain([big, text, ...todo.map((step) => [step.title, step.text, ...step.steps].filter(Boolean).join(": "))].filter(Boolean).join(" | "));
};
const ofModes = (...modes: TerrainModes["modes"]) => terrainTold({ modes: [driven("STANDARD", 117_000, 2850), ...modes] });
const fact = (seen: TerrainModesSnapshot, gone: Gone | null = PANEL) => {
  const [{ mark, words, note }] = factsOfTerrain(seen, gone);
  return plain(`${mark} ${words}: ${note}`);
};

beforeEach(() => {
  window.localStorage.clear();
  act(() => setLanguage("uk"));
});

describe("how far the car was driven in each of its modes for rough ground (ADR-0068)", () => {
  it.each([
    ["NO_CHECK", "Це авто не рахує, де ним їздили", /Terrain Response, і то не всі/],
    ["NOT_IN_DATA", "Читання лічильників бездоріжжя в даних ще немає", /старші за програму/],
    ["NOT_KEPT", "Блок не дає лічильників бездоріжжя", /відповів відмовою/],
  ] as const)("is locked where there is nothing to show, and says why: %s", async (offer, head, words) => {
    const car = await checked({ terrainOffer: () => offer });
    fireEvent.click(menu("mileage"));
    expect(views()).toEqual(["Пробіг *", "Аварії", "Сигналізація", "Бездоріжжяще закрита"]);
    fireEvent.click(key(/^Бездоріжжя/));
    const window = within(screen.getByRole("dialog"));
    expect(window.getByRole("heading")).toHaveTextContent(head);
    expect(window.getByText(words)).toBeVisible();
    fireEvent.click(window.getByRole("button", { name: "Закрити" }));
    expect([views()[0], asked(car)]).toEqual(["Пробіг *", 0]);
  });

  it("is read when its view is first opened, and draws the whole way and the last of it ground by ground", async () => {
    const car = await checked({ terrain: terrainTold({ read: "WAITING", modes: [], faults: null }, { state: "RUNNING" }) });
    fireEvent.click(menu("mileage"));
    expect(asked(car)).toBe(0);
    fireEvent.click(key("Бездоріжжя"));
    await waitFor(() => expect(said()).toBe("ПідсумокПовторитиЧитаю лічильники режимівЦе кілька секунд. Запалювання не вимикайте."));
    expect(tiles()).toEqual(["Бездоріжжям | — | зчитую", "Час | — | зчитую", "Найбільше | — | зчитую", "Пробіг | 118 000 км | за панеллю приладів"]);
    expect(facts()).toEqual(["Лічильники режимів їздизчитую…", "Коди в цьому блоцізчитую…"]);
    expect([names(), columns()]).toEqual([[], []]);
    car.set({ terrain: ROUGH });
    await waitFor(() => expect(said()).toContain("Їздило бездоріжжям"));
    expect(tiles()).toEqual(["Бездоріжжям | 3 340 км | 2,8 % усього шляху", "Час | 156 год | у режимах бездоріжжя", "Найбільше | 2 480 км | трава, гравій і сніг", "Пробіг | 118 000 км | за панеллю приладів"]);
    expect(names()).toEqual(["Звичайний режим | 114 320 км | 2 790 год · 41 км/год", "Бездоріжжя | 3 340 км | 2,8 % шляху"]);
    expect(columns()).toEqual(["2 480 км", "640 км", "90 км", "130 км"]);
    expect(grounds()).toEqual([
      "Трава, гравій, сніг 2 480 км, 76 год · 33 км/год",
      "Багнюка й колії 640 км, 53 год · 12 км/год",
      "Пісок 90 км, 5 год · 18 км/год",
      "Каміння 130 км, 22 год · 6 км/год",
    ]);
    expect([...document.querySelectorAll<HTMLElement>(".trcol i")].map((one) => one.style.height)).toEqual(["100%", "25.81%", "3.63%", "5.24%"]);
    expect(said()).toBe(
      "ПідсумокПовторитиЇздило бездоріжжям860 км — багнюкою, піском і камінням. Решта — трава, гравій і сніг: це могла бути й зимова дорога." +
        "Що оглянутиЗахист знизу, пороги й важелі.Оливу в редукторах: чи не потрапила вода.Звіт перевіркиПідсумок збережено в історії сесій.",
    );
    expect(facts()).toEqual(["Лічильники сходяться з пробігомразом 117 660 км зі 118 000", "Кодів у цьому блоці немаєвін рахує режими Terrain Response"]);
    // It stands until the person asks for it again.
    fireEvent.click(menu("battery"));
    fireEvent.click(menu("mileage"));
    expect(views()).toEqual(["Пробіг", "Аварії", "Сигналізація", "Бездоріжжя *"]);
    expect(asked(car)).toBe(1);
    fireEvent.click(key("Повторити"));
    await waitFor(() => expect(asked(car)).toBe(2));
  });

  it("says what nobody can see where no mode was on, and does not call roads anything else", async () => {
    await opened({ terrain: DYNAMIC });
    await waitFor(() => expect(said()).toContain("Бездоріжжя не вмикалиУсі 117 720 км — у дорожніх режимах.Чого тут не видноРежим вмикає водій."));
    expect(names()).toEqual(["Звичайний режим | 112 900 км | 2 760 год · 41 км/год", "Динамічний режим | 4 820 км | 78 год · 62 км/год", "Бездоріжжя | 0 км | 0 % шляху"]);
    expect([columns(), document.querySelector(".trnone")?.textContent, document.querySelector(".trbeam")]).toEqual([["", "", "", ""], "Жодного з цих режимів не вмикали", null]);
    expect(grounds()[1]).toBe("Багнюка й колії не вмикали, 0 год");
    expect(tiles().slice(0, 3)).toEqual(["Бездоріжжям | 0 км | 0 % усього шляху", "Час | 0 год | у режимах бездоріжжя", "Найбільше | — | жодного режиму"]);
  });

  it("draws what was not counted where the counters began anew", async () => {
    await opened({ terrain: ANEW });
    await waitFor(() => expect(said()).toContain("Лічильники почали спочаткуПриблизно на 105 600 км. Що було до того, невідомо."));
    expect(names()).toEqual(["Не нараховано | 105 600 км | до того, як почали спочатку", "Звичайний режим | 11 900 км | 300 год · 40 км/год", "Бездоріжжя | 500 км | 4 % нарахованого"]);
    expect([...document.querySelectorAll<HTMLElement>(".trbar i")].map((one) => `${one.className} ${Number(one.style.flexGrow).toFixed(1)}`)).toEqual(["lost 89.5", "road 10.1", "off 0.4"]);
    expect(columns()).toEqual(["310 км", "190 км", "не вмикали", "не вмикали"]);
    expect(tiles()[0]).toBe("Бездоріжжям | 500 км | 4 % нарахованого");
    expect(facts()[0]).toBe("Лічильники знають не весь пробігразом 12 400 км зі 118 000");
  });

  it("marks the panel's own number where the counters have gone past it, and leads to the mileage and back", async () => {
    const car = await opened({ terrain: MORE });
    await waitFor(() => expect(said()).toContain("Більше, ніж на панеліЛічильники нарахували на 46 900 км більше, ніж показує панель приладів."));
    expect(names()).toEqual(["Звичайний режим | 161 200 км | 3 930 год · 41 км/год", "Понад панель приладів | +46 900 км | звідки вони, невідомо", "Бездоріжжя | 3 700 км | 2,2 % нарахованого"]);
    expect(plain(document.querySelector(".trmark")?.textContent)).toBe("118 000 км на панелі приладів");
    const over = document.querySelector<HTMLElement>(".trbar u");
    expect([over?.style.left, over?.style.right]).toEqual(["71.56%", "2.24%"]);
    expect(facts()[0]).toBe("Лічильники нарахували більшеразом 164 900 км, а пробіг 118 000");
    // What is here already wants no cable.
    car.set({ cable: "NO_ADAPTER" });
    await waitFor(() => expect(key("Повторити")).toBeDisabled());
    fireEvent.click(within(document.querySelector<HTMLElement>(".spdo") as HTMLElement).getByRole("button", { name: "Пробіг" }));
    expect(views()[0]).toBe("Пробіг *");
    fireEvent.click(key("← Повернутися до бездоріжжя"));
    expect(views()[3]).toBe("Бездоріжжя *");
    expect(asked(car)).toBe(1);
  });

  it("has the columns of this car alone: where there is no crawl over rocks, three", async () => {
    await opened({ terrain: ofModes(driven("GRASS_GRAVEL_SNOW", 600, 18), driven("MUD_RUTS", 30, 2), driven("SAND", 0, 0)) });
    await waitFor(() => expect(columns()).toEqual(["600 км", "30 км", "не вмикали"]));
    expect([document.querySelectorAll(".trsoil").length, document.querySelector<HTMLElement>(".trground")?.style.getPropertyValue("--col")]).toEqual([3, "3"]);
  });

  it("does not wait for a block whose car is gone", async () => {
    const car = await opened({ terrain: terrainTold({ read: "WAITING", modes: [], faults: null }, { state: "RUNNING" }) });
    await waitFor(() => expect(said()).toContain("Читаю лічильники"));
    car.set({ cable: "NO_ADAPTER" });
    await waitFor(() => expect(said()).toContain("Блок не відповів"));
  });

  it("is told of in the session's history", async () => {
    await opened({ terrain: ROUGH });
    await waitFor(() => expect(said()).toContain("Їздило бездоріжжям"));
    fireEvent.click(menu("sessions"));
    fireEvent.click(screen.getAllByRole("button", { name: /^Деталі/ })[0]);
    const kept = Object.fromEntries([...document.querySelectorAll(".bfacts dt")].map((dt) => [dt.textContent, plain(dt.nextElementSibling?.textContent)]));
    expect(kept).toMatchObject({ Бездоріжжя: "3 340 км із 117 660 км нарахованих", "Що зроблено": expect.stringMatching(/режими бездоріжжя/) as string });
    expect(figuresOfTerrain(ROUGH.told)?.lines.map((line) => line.map(plain))).toEqual([
      ["Звичайний режим", "114 320 км", "2 790 год"],
      ["Трава, гравій, сніг", "2 480 км", "76 год"],
      ["Багнюка й колії", "640 км", "53 год"],
      ["Пісок", "90 км", "5 год"],
      ["Каміння", "130 км", "22 год"],
    ]);
  });
});

describe("the report before buying (ADR-0062)", () => {
  const ofReport = () => {
    const view = viewOf(session.getState());
    if (view === null) throw new Error("no car");
    return Object.fromEntries(buyingOf(session.getState(), view).topics.map(({ name, says, words, todo }) => [name, plain([says, words, todo].filter(Boolean).join(" | "))]));
  };
  const papers = async () => {
    fireEvent.click(screen.getByRole("button", { name: "Звіт перевірки" }));
    fireEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Перед купівлею" }));
    await waitFor(() => expect(document.querySelectorAll(".sheet.buy").length).toBe(2));
  };

  it("has a line of its own, and reads the counters for it where nobody has opened their view", async () => {
    const car = await checked({ edition: "PROFESSIONAL", terrain: ROUGH, past: pastTold() });
    await papers();
    expect(car.asked.filter((what) => ["crashes", "terrain", "past"].includes(what))).toEqual(["crashes", "terrain", "past"]);
    expect(ofReport().Бездоріжжя).toBe(
      "ASK | 3 340 км із 117 660 км: трава, гравій і сніг — 2 480 км; багнюка — 640 км; каміння — 130 км; пісок — 90 км. | Огляньте захист знизу, пороги й важелі, перевірте оливу в редукторах.",
    );
    expect(ofReport().Пробіг).toMatch(/^FINE/);
  });

  it("doubts the panel where the counters have gone past it", async () => {
    await checked({ edition: "PROFESSIONAL", terrain: MORE, past: pastTold() });
    await papers();
    expect(ofReport().Пробіг).toMatch(/^ASK \| На панелі приладів 118 000 км, а лічильники режимів їзди нарахували 164 900 км\. \| Спитайте, чи міняли панель/);
  });

  it("has none for a car that counts no such thing, and says so where the block keeps silent", async () => {
    await checked({ edition: "PROFESSIONAL", terrainOffer: () => "NO_CHECK", past: pastTold() });
    await papers();
    expect(Object.keys(ofReport())).not.toContain("Бездоріжжя");
  });

  it("says what a winter road may be, and asks about counters that began anew", () => {
    const sold = (seen: TerrainModesSnapshot, gone: Gone | null = PANEL) => {
      const its = terrainForBuyer(seen.told, gone);
      return its === null ? null : plain([its.isToAsk ? "ASK" : "FINE", its.words, its.todo].filter(Boolean).join(" | "));
    };
    expect(sold(ofModes(driven("GRASS_GRAVEL_SNOW", 900, 20), driven("MUD_RUTS", 2, 0.5)))).toBe("FINE | У режимі «трава, гравій, сніг» 900 км із 117 902 км: це могла бути й зимова дорога.");
    expect(sold(ofModes(driven("MUD_RUTS", 4, 1)))).toBe("FINE | Режими бездоріжжя лише пробували, а всього нараховано 117 004 км.");
    expect(sold(DYNAMIC)).toMatch(/^FINE \| За 117 720 км режимів бездоріжжя не вмикали\./);
    expect(sold(ANEW)).toBe(
      "ASK | Лічильники почали спочатку приблизно на 105 600 км: що було до того, невідомо. Відтоді: трава, гравій і сніг — 310 км; багнюка — 190 км. | Спитайте, чи їх стирали й навіщо, і чи міняли блок. Огляньте авто знизу.",
    );
    expect(sold(terrainTold({ read: "NO_ANSWER", modes: [] }))).toBeNull();
  });
});

describe("what is said of the modes", () => {
  it("is no rough ground where it may have been a winter road, or a switch somebody has tried", () => {
    expect(told(ofModes(driven("GRASS_GRAVEL_SNOW", 900, 20), driven("MUD_RUTS", 0, 0)))).toMatch(/^Лише трава, гравій, сніг \| 900 км у цьому режимі\. Його вмикають і на звичайній зимовій дорозі\. \| Чого тут не видно/);
    expect(told(ofModes(driven("GRASS_GRAVEL_SNOW", 900, 20), driven("MUD_RUTS", 3, 0.4)))).toContain("Інші режими хіба що пробували: 3 км.");
    expect(told(ofModes(driven("MUD_RUTS", 4, 1), driven("SAND", 0, 0)))).toMatch(/^Режими лише пробували \| Бездоріжжям тут усього 4 км із 117 004 км\./);
    // Whole kilometres are kept: one that was on for a minute has none.
    const tried = ofModes(driven("MUD_RUTS", 0, 0.05), driven("SAND", 0, 0));
    expect(told(tried)).toMatch(/^Режими лише пробували \| Бездоріжжям тут менше кілометра\./);
    expect(wayOf(tried, PANEL)?.grounds.map(({ km, note }) => plain(`${km} ${note}`))).toEqual(["менше 1 км 3 хв", "null 0 год"]);
    expect(plain(endOfTerrain(tried.told))).toBe("менше 1 км із 117 000 км нарахованих");
    expect(told(ofModes(driven("MUD_RUTS", 50, 4), driven("SAND", 0, 0)))).toMatch(/^Їздило бездоріжжям \| 50 км — багнюкою\. \| Що оглянути/);
    expect(told(terrainTold())).toMatch(/^Бездоріжжя не вмикали \| Усі 117 660 км — у звичайному режимі\./);
  });

  it("sets the counters against the mileage without a reproach for a few in a hundred of it", () => {
    const counted = (km: number) => terrainTold({ modes: [driven("STANDARD", km, km / 40), ...ROADS] });
    expect(fact(counted(113_000))).toBe("GOOD Лічильники сходяться з пробігом: разом 113 000 км зі 118 000");
    expect(fact(counted(100_000))).toBe("WARN Нараховано менше за пробіг: разом 100 000 км зі 118 000");
    expect(told(counted(100_000))).toMatch(/^Бездоріжжя не вмикали/);
    expect(fact(counted(94_000))).toMatch(/^BAD Лічильники знають не весь пробіг/);
    expect(fact(counted(123_500))).toMatch(/^GOOD/);
    expect(fact(counted(125_000))).toMatch(/^BAD Лічильники нарахували більше/);
    // A car nearly new: a thousand kilometres between the two say nothing.
    expect(fact(counted(1_500), { value: 2_400, unit: "km", isPanel: true })).toMatch(/^GOOD/);
    expect(told(counted(0))).toMatch(/^Лічильники почали спочатку \| Приблизно на 118 000 км\./);
    expect(told(counted(0), null)).toBe("Лічильники порожні | Жодного кілометра ще не нараховано.");
    // By the other blocks where the panel has told nothing, and by nothing where it counts in other units.
    expect(told(MORE, { value: 118_000, unit: "km", isPanel: false })).toMatch(/^Більше, ніж пробіг \| Лічильники нарахували на 46 900 км більше, ніж пам’ятають інші блоки\./);
    expect(fact(MORE, { value: 73_000, unit: "mi", isPanel: true })).toBe("WAITING Порівняти з пробігом не вийде: його рахують не в кілометрах");
    expect(fact(MORE, null)).toBe("WAITING Порівняти з пробігом не вийде: авто його не назвало");
  });

  it("names the answer that was not one", () => {
    const empty = (readAs: TerrainModes["read"]) => terrainTold({ read: readAs, modes: [] });
    expect(told("failed")).toContain("Прочитати не вдалося");
    expect(told(empty("NO_ANSWER"))).toMatch(/^Блок не відповів \| Якщо перемикача Terrain Response у цьому авто немає, то немає й блока\./);
    expect(told(empty("NOT_NOW"))).toContain("Блок відповів: не зараз | Лічильники в нього є");
    expect(told(empty("REFUSED"))).toContain("Блок лічильників не дає");
    expect(told(empty("NOT_UNDERSTOOD"))).toContain("Лічильники не зрозумілі");
    // One of the distances is missing: the sum of the rest is no sum.
    const partly = terrainTold({ read: "NO_ANSWER", modes: [driven("STANDARD", 114_320, 2790)] });
    expect(told(partly)).toMatch(/^Блок відповів не на все/);
    expect([wayOf(partly, PANEL), endOfTerrain(partly.told), endOfTerrain(empty("NO_ANSWER").told)]).toEqual([null, null, null]);
    // A time that was not told is not told here either.
    const timeless = ofModes(driven("MUD_RUTS", 50, null), driven("SAND", 0, 0));
    expect(plain(Object.values(tilesOfTerrain(timeless, PANEL)[1]).join(" | "))).toBe("Час | — | час невідомий");
    expect(wayOf(timeless, PANEL)?.grounds[0].note).toBe("час невідомий");
    expect([0, 40, 1500, 3600 * 5.4, 3600 * 20, 3600 * 2760].map((seconds) => plain(timeText(seconds)))).toEqual(["0 год", "менше 1 хв", "25 хв", "5,4 год", "20 год", "2 760 год"]);
  });

  it("is said in one language at a time", () => {
    const seen = [ROUGH, DYNAMIC, ANEW, MORE, terrainTold(), ofModes(driven("GRASS_GRAVEL_SNOW", 900, 20), driven("MUD_RUTS", 3, null)), ofModes(driven("MUD_RUTS", 0, 0.05))];
    const states = (["NO_ANSWER", "NOT_NOW", "REFUSED", "NOT_UNDERSTOOD"] as const).map((readAs) => terrainTold({ read: readAs, modes: [] }, {}));
    const all = () =>
      [null, "failed" as const, ...seen, ...states]
        .flatMap((one) => [
          told(one),
          told(one, null),
          ...tilesOfTerrain(one, PANEL).flatMap(({ title, figure, words }) => [title, figure, words]),
          ...factsOfTerrain(one, PANEL).flatMap(({ words, note }) => [words, note ?? ""]),
          JSON.stringify(wayOf(one, PANEL)),
          one === null || one === "failed" ? "" : `${endOfTerrain(one.told)} ${JSON.stringify(figuresOfTerrain(one.told))} ${JSON.stringify(terrainForBuyer(one.told, PANEL))}`,
        ])
        .join(" ");
    act(() => setLanguage("en"));
    expect(told(ROUGH)).toContain("Driven off-road | 860 km through mud, sand and rocks. The rest is grass, gravel and snow: that may have been a winter road too.");
    expect(all()).not.toMatch(/[а-яіїєґ]/i);
    act(() => setLanguage("ru"));
    expect(told(ROUGH)).toContain("Ездило по бездорожью | 860 км — по грязи, песку и камням. Остальное — трава, гравий и снег: это могла быть и зимняя дорога.");
    expect(all()).not.toMatch(/[іїєґ]/i);
  });
});

describe("the digital model that was driven off the road", () => {
  it("is offered where the car counts its modes, and is no set of faults", () => {
    const shows = { terrain: false } as Shows;
    for (const scenario of [ROUGH_GROUND, ERASED_COUNTERS]) {
      expect([isFaults(scenario), canShow(scenario, shows), canShow(scenario, { ...shows, terrain: true })]).toEqual([false, false, true]);
    }
    expect([ROUGH_GROUND, ERASED_COUNTERS].map((scenario) => troubleOf({ scenario } as Model))).toEqual(["Їздило бездоріжжям", "Стерті лічильники бездоріжжя"]);
  });
});
