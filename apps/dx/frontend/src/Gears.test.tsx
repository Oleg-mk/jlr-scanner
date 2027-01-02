import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";
import { App } from "./App";
import type { GearsHint, GearsNow, GearsSnapshot, KeptSession } from "./contracts.generated";
import { keptGears } from "./course";
import { endOfGears, factsOfGears, figuresOfGears, groupsOf, orderOfGears, tilesOfGears } from "./gearsView";
import { PAGES, type PageId } from "./pages";
import { CarSession, type Pace } from "./session";
import { fake, gearsCheck, gearsOf, now, waiting, type Fake } from "./test/fake";
import { setLanguage } from "./words";

/** «Передачі коробки», the other view of «Коробка передач» (ADR-0057, amended; the owner's «Так, будуємо» of 2026-12-30). */
const QUICK: Pace = { watch: 5, follow: 1, askAgain: 5, askFor: 20, volts: 5, restart: 1 };
let session: CarSession;
const checked = async (more: Parameters<typeof fake>[0] = {}): Promise<Fake> => {
  const car = fake({ cable: "ADAPTER_DETECTED", gearsOffer: () => true, ...more });
  session = new CarSession(car.core, QUICK);
  render(<App session={session} />);
  await screen.findByText(/прочитано \d+/);
  return car;
};
const key = (name: string | RegExp) => screen.getByRole("button", { name });
const menu = (id: PageId) => [...document.querySelectorAll<HTMLElement>(".nav button")][PAGES.findIndex((page) => page.id === id)];
const plain = (text: string | null | undefined) => (text ?? "").replaceAll("\u00a0", " ").replaceAll("\u2060", "");
const said = () => plain(document.querySelector(".spdo")?.textContent);
const heads = () => [...document.querySelectorAll(".headbtns button")].map((one) => one.textContent);
const shown = () => document.querySelector(".gbpanel h3")?.textContent;
const tiles = () => [...document.querySelectorAll(".stats > .stat")].map((one) => plain(["div", "small", "strong"].map((part) => one.querySelector(part)?.textContent).join(" | ")));
/** A gear's row: "4 | четверта | E | не вмикається". */
const rows = () =>
  [...document.querySelectorAll(".gkrows > li")].map((row) =>
    [row.querySelector("b")?.textContent, row.querySelector("span")?.textContent, [...row.querySelectorAll(".gkdisc")].map((one) => one.textContent).join("+"), row.querySelector("em")?.textContent].map(plain).join(" | "),
  );

const step = (hint: GearsHint, gear: string, seconds: number | null = null): GearsNow => ({ hint, gear, onTheRoad: /\d/.test(gear), seconds });
/** Third gear, for the seventh second of ten. */
const third = (more: Partial<GearsSnapshot> = {}) =>
  gearsCheck({
    state: "RUNNING",
    verdict: null,
    finding: null,
    gears: gearsOf({ name: "3", mark: "HOLDING", seconds: 7 }, ...waiting("4", "5")),
    moment: { engaged: "3", asked: "3", revs: now(1640, 1000, 3000), oil: now(71, 50, 110), sport: true },
    now: step("HOLD", "3", 3),
    ...more,
  });
const FOURTH = { name: "4", mark: "FAILS", seconds: 0, inVain: 14, stayed: "3" } as const;
const FIFTH = { name: "5", mark: "FAILS", seconds: 0, inVain: 11, stayed: "3" } as const;
/** The fourth was asked for in vain, and the person has stopped there. */
const failed = (more: Partial<GearsSnapshot> = {}) =>
  gearsCheck({
    finding: "FAILS",
    gears: gearsOf(FOURTH, ...waiting("5")),
    moment: { engaged: "3", asked: "4", revs: now(1910, 1000, 3000), oil: now(79, 50, 110), sport: true },
    gearboxCodes: ["P2704"],
    ...more,
  });
/** What the quarter says, in one line, without a car to ask. */
const told = (check: GearsSnapshot | "failed" | null, isKept = false) => {
  const { big, text, now: moment, todo, foot } = orderOfGears(check, isKept);
  const steps = todo.map((one) => [one.title, one.text, ...one.steps].filter(Boolean).join(": "));
  return plain([big, text, moment && `[${moment.mark}] ${moment.title}: ${moment.text}`, ...steps, foot].filter(Boolean).join(" | "));
};

beforeEach(() => {
  window.localStorage.clear();
  act(() => setLanguage("uk"));
});

describe("whether every gear engages (ADR-0057)", () => {
  it("is a view of the gearbox's page only where the car has that check", async () => {
    const car = await checked({ gearsOffer: () => false });
    fireEvent.click(menu("gearbox"));
    await waitFor(() => expect(said()).toContain("Коробка все одно смикає?Ці числа причини не показують."));
    expect(document.querySelector(".gbpanel .seg")).toBeNull();
    expect(car.asked).not.toContain("gears");
  });

  it("is led to from the clutches that are in order, begins by itself, and has a way back to them", async () => {
    const car = await checked();
    fireEvent.click(menu("gearbox"));
    await waitFor(() => expect(said()).toContain("Перевірте, чи вмикається й тримається кожна передача."));
    fireEvent.click(key("Перевірити передачі"));
    await waitFor(() => expect(said()).toContain("Усі передачі працюють"));
    expect([shown(), heads()[0]]).toEqual(["Передачі коробки", "← Повернутися до фрикціонів коробки"]);
    expect(key("Передачі")).toHaveAttribute("aria-pressed", "true");
    fireEvent.click(key("← Повернутися до фрикціонів коробки"));
    expect(shown()).toBe("Фрикціони коробки");
    // What the clutches have learned is known by now, and stays.
    expect(car.asked.filter((what) => what.startsWith("gear"))).toEqual(["gearbox", "gears"]);
  });

  it("ends with its view, and begins anew when that is opened again", async () => {
    const car = await checked({ gears: third() });
    fireEvent.click(menu("gearbox"));
    fireEvent.click(key("Передачі"));
    await waitFor(() => expect(said()).toContain("Тримайте третю"));
    fireEvent.click(key("Фрикціони"));
    await waitFor(() => expect(car.asked).toContain("gears stop"));
    expect(shown()).toBe("Фрикціони коробки");
    fireEvent.click(key("Передачі"));
    await waitFor(() => expect(car.asked.filter((what) => what === "gears")).toHaveLength(2));
    // The other page of the menu ends it too, and the view that was open is there on the way back.
    fireEvent.click(menu("overview"));
    await waitFor(() => expect(car.asked.filter((what) => what === "gears stop")).toHaveLength(2));
    fireEvent.click(menu("gearbox"));
    expect(shown()).toBe("Передачі коробки");
  });

  it("shows the gear that is in, its seconds, and what the driver does now", async () => {
    const car = await checked({ gears: third() });
    fireEvent.click(menu("gearbox"));
    fireEvent.click(key("Передачі"));
    await waitFor(() => expect(rows()).toHaveLength(8));
    expect(tiles()).toEqual(["Передача | ✓як треба | 3", "Оберти | ✓як треба | 1 640 об/хв", "Олива коробки | ✓прогріта | 71 °C", "Режим S | ✓як треба | увімкнено"]);
    expect(rows()).toEqual([
      "P | паркування |  | 10 секунд",
      "N | нейтраль |  | 10 секунд",
      "R | задній хід | B+D | 10 секунд",
      "1 | перша | D | 10 секунд",
      "2 | друга | C | 10 секунд",
      "3 | третя | B | 7 з 10",
      "4 | четверта | E | попереду",
      "5 | п’ята | B+E | попереду",
    ]);
    expect(document.querySelectorAll(".gkface path")).toHaveLength(10);
    expect(document.querySelectorAll(".gkface path.on")).toHaveLength(7);
    expect(said()).toBe(
      "ПідсумокЗупинитиПеревірено 5 з 8Кожна має ввімкнутися й протриматися 10 секунд.Тримайте третюще 3 секундиУ дорозіЇдьте вдвох: ноутбук у пасажира.Увімкніть режим S.Передачі від 1 до 5 вмикайте пелюстками.Оберти: 1 000–3 000.",
    );
    fireEvent.click(key("Зупинити"));
    await waitFor(() => expect(said()).toContain("Ті, що ввімкнулися, тримаються. Решту не перевірено."));
    expect(car.asked.slice(car.asked.indexOf("gears stop"))).toContain("keep");
  });

  it("names the gear that does not engage and its clutch, and opens the report a specialist needs, with every gear in it", async () => {
    await checked({ gears: failed() });
    fireEvent.click(menu("gearbox"));
    fireEvent.click(key("Передачі"));
    await waitFor(() => expect(said()).toContain("Четверта не вмикається"));
    expect(said()).toContain("Блок просив її 14 секунд, коробка лишалася на третій. Цю передачу вмикає фрикціон E.");
    expect(said()).toContain("Розберіться з кодами.Повторіть перевірку.Не минає? Покажіть звіт спеціалісту.");
    expect(rows().slice(-2)).toEqual(["4 | четверта | E | не вмикається", "5 | п’ята | B+E | не перевірено"]);
    expect(document.querySelector(".gkface")).toHaveClass("off");
    fireEvent.click(key("Звіт перевірки"));
    const report = screen.getByRole("dialog");
    expect(plain(report.textContent)).toContain("Передачі коробки: четверта не вмикається.");
    const row = (name: string) => [...(within(report).getByText(name).closest("tr")?.children ?? [])].map((cell) => plain(cell.textContent));
    expect(row("4 · четверта")).toEqual(["4 · четверта", "E", "не вмикається: 14 секунд, коробка лишалася на третій"]);
    expect(row("R · задній хід")).toEqual(["R · задній хід", "B і D", "10 секунд без перерви"]);
  });

  it("is told of in the session's history, this one's and an earlier one's", async () => {
    const earlier: KeptSession = {
      startedUnixMs: new Date(2026, 10, 14, 10).getTime(),
      car: null,
      answered: ["TCM"],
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
      gears: { finding: "FAILS", gears: gearsOf(FOURTH, ...waiting("5")) },
      fuelTrim: null,
      adblue: null,
      timingChain: null,
      crashRecords: null,
      alarmMemory: null,
      terrainModes: null,
      mayBeGateway: [],
      writtenBy: null,
    };
    await checked({ history: { kept: true, sessions: [earlier], unreadable: 0 } });
    fireEvent.click(menu("gearbox"));
    fireEvent.click(key("Передачі"));
    await waitFor(() => expect(said()).toContain("Підсумок збережено в історії сесій."));
    fireEvent.click(menu("sessions"));
    await waitFor(() => expect(document.querySelectorAll("tbody tr").length).toBeGreaterThan(1));
    const facts = () => Object.fromEntries([...document.querySelectorAll(".bfacts dt")].map((dt) => [dt.textContent, plain(dt.nextElementSibling?.textContent)]));
    const details = screen.getAllByRole("button", { name: /^Деталі/ });
    fireEvent.click(details[0]);
    expect(facts()).toMatchObject({ "Передачі коробки": "усі передачі вмикаються", "Що зроблено": expect.stringMatching(/передачі коробки$/) });
    fireEvent.click(details[1]);
    expect(facts()["Передачі коробки"]).toBe("четверта не вмикається");
  });

  it("says what the driver does at this very moment", () => {
    const at = (now: GearsNow, moment: Partial<GearsSnapshot["moment"]> = {}) => told(third({ now, moment: { ...third().moment, ...moment } })).split(" | ")[2];
    expect(at(step("START_THE_ENGINE", "P"))).toBe("[NEXT] Заведіть двигун: інакше не перевірити");
    expect(at(step("WARM_THE_OIL", "P"))).toBe("[BAD] Прогрійте коробку: треба від 50 до 110 °C");
    expect(at(step("LET_IT_COOL", "3"))).toBe("[BAD] Хай охолоне: треба від 50 до 110 °C");
    expect(at(step("SELECT", "N"))).toBe("[NEXT] Увімкніть N: гальмо натиснуте");
    expect(at(step("HOLD", "N", 1))).toBe("[NEXT] Тримайте N: ще 1 секунду");
    expect(at(step("SELECT", "4"))).toBe("[NEXT] Увімкніть четверту: і тримайте її");
    // From standing still one drives off first.
    expect(at(step("SELECT", "1"), { engaged: "R", asked: "R" })).toBe("[NEXT] Рушайте: і ввімкніть першу");
    expect(at(step("DOES_NOT_ENGAGE", "4", 8))).toBe("[BAD] Четверта не вмикається: уже 8 секунд");
    expect(at(step("DOES_NOT_ENGAGE", "R", 5))).toBe("[BAD] Задній хід не вмикається: уже 5 секунд");
    expect(at(step("CHOOSE_SPORT", "1"))).toBe("[BAD] Увімкніть режим S: секунди стоять");
    expect(at(step("MORE_REVS", "3"))).toBe("[BAD] Додайте обертів: треба від 1 000 до 3 000");
    expect(at(step("FEWER_REVS", "3"))).toBe("[BAD] Зменшіть оберти: треба від 1 000 до 3 000");
  });

  it("tells of the part of the way the person is on, and of what comes after it", () => {
    const standing = third({ now: step("HOLD", "N", 4), gears: gearsOf({ name: "N", mark: "HOLDING", seconds: 6 }, ...waiting("R", "1", "2", "3", "4", "5")) });
    expect(told(standing)).toBe(
      "Перевірено 1 з 8 | Кожна має ввімкнутися й протриматися 10 секунд. | [NEXT] Тримайте N: ще 4 секунди | На місці: Двигун працює, гальмо натиснуте.: Вмикайте P, N і R по черзі.: Далі 5 передач у дорозі, удвох.",
    );
    // With the road behind there is nothing after it.
    expect(told({ ...standing, gears: gearsOf(...waiting("R")) })).not.toContain("Далі");
    expect(told(third({ now: null }))).toBe("Зчитую, яка передача ввімкнена.");
  });

  it("counts a gear that failed among those checked once another one is asked for", () => {
    expect(told(third({ now: step("DOES_NOT_ENGAGE", "4", 8), gears: gearsOf(FOURTH, ...waiting("5")) }))).toContain("Перевірено 6 з 8");
    expect(told(third({ now: step("HOLD", "5", 9), gears: gearsOf(FOURTH, { name: "5", mark: "HOLDING", seconds: 1 }) }))).toContain("Перевірено 7 з 8");
  });

  it("has a cross on the one number the box speaks of, and on no other", () => {
    const moment = { engaged: "2", asked: "2", revs: now(700, 1000, 3000), oil: now(120, 50, 110), sport: false };
    const words = (now: GearsNow | null, more: Partial<GearsSnapshot["moment"]> = {}) =>
      tilesOfGears(third({ now, moment: { ...moment, ...more } })).map((one) => plain(`${one.mark === "BAD" ? "✗" : one.mark === "GOOD" ? "✓" : ""}${one.words}`));
    expect(words(step("LET_IT_COOL", "2"))).toEqual(["✓як треба", "двигун працює", "✗до 110", "потрібен у дорозі"]);
    expect(words(step("CHOOSE_SPORT", "2"))).toEqual(["✓як треба", "двигун працює", "зараз", "✗потрібен зараз"]);
    expect(words(step("MORE_REVS", "2"))).toEqual(["✓як треба", "✗від 1 000", "зараз", "потрібен у дорозі"]);
    expect(words(step("DOES_NOT_ENGAGE", "3", 6), { asked: "3" })).toEqual(["✗потрібна 3", "двигун працює", "зараз", "потрібен у дорозі"]);
    // On the spot neither the revs nor the mode is asked for.
    const standing = { engaged: "N", asked: "N", revs: { ...now(720), min: 1000, max: 3000 }, oil: now(64, 50, 110) };
    expect(words(step("HOLD", "N", 4), standing)).toEqual(["✓як треба", "двигун працює", "✓прогріта", "потрібен у дорозі"]);
    expect(words(null, { engaged: null, revs: now(null), oil: now(null), sport: null })).toEqual(["зчитую…", "зчитую…", "зчитую…", "зчитую…"]);
  });

  it("says what a gear asked for in vain comes to, and what to do in what order", () => {
    expect(told(failed({ engineCodes: ["P0420"] }), true)).toBe(
      "Четверта не вмикається | Блок просив її 14 секунд, коробка лишалася на третій. Цю передачу вмикає фрикціон E. | Що робити: Розберіться з кодами.: Повторіть перевірку.: Не минає? Покажіть звіт спеціалісту. | Підсумок збережено в історії сесій.",
    );
    expect(told(failed({ gearboxCodes: null, engineCodes: ["P0420"] }))).toContain("Розберіться з кодами.");
    expect(told(failed({ gearboxCodes: [] }))).toContain("Що робити: Повторіть перевірку.");
    // Of several it is the clutch they share that is told, and it is not guessed where they share none.
    expect(told(failed({ gears: gearsOf(FOURTH, FIFTH) }))).toContain("Четверта і п’ята не вмикаються | Блок просив кожну, коробка лишалася на третій. Спільний для них фрикціон E.");
    expect(told(failed({ gears: gearsOf({ ...FOURTH, name: "2", stayed: "1" }, FOURTH) }))).toContain("Друга і четверта не вмикаються | Блок просив кожну, та коробка їх не вмикала. | ");
    const reverse = { ...FOURTH, name: "R", stayed: null };
    expect(told(failed({ gears: gearsOf(reverse) }))).toContain("Задній хід не вмикається | Блок просив його 14 секунд, коробка лишалася без передачі. Цю передачу вмикають фрикціони B і D.");
  });

  it("says of a gearbox that is well what was seen of it, and does not hush up a slow gear or a code", () => {
    expect(told(gearsCheck(), true)).toBe(
      "Усі передачі працюють | Кожна ввімкнулася й протрималася 10 секунд. Вищі передачі вмикають ті самі фрикціони. | Коробка все одно смикає?: Подивіться коди інших блоків і покажіть коробку спеціалісту. | Підсумок збережено в історії сесій.",
    );
    expect(told(gearsCheck({ gears: gearsOf({ name: "4", inVain: 7, stayed: "3" }) }))).toContain("Найдовше коробка вмикала четверту: 7 секунд.");
    expect(told(gearsCheck({ gearboxCodes: ["P2704"] }))).toContain("У блоці коробки є коди: Передачі тримаються, та спершу розберіться з кодами.");
  });

  it("does not take a gearbox for a good one where the check was not made to its end", () => {
    const stopped = (more: Partial<GearsSnapshot>) => told(gearsCheck({ verdict: "ENDED", finding: "UNFINISHED", ...more }), true);
    const some = gearsOf(...waiting("3", "4", "5"));
    expect(stopped({ gears: some })).toBe("Перевірено 5 з 8 | Ті, що ввімкнулися, тримаються. Решту не перевірено. | Щоб перевірити всі, натисніть «Повторити». | Підсумок збережено в історії сесій.");
    expect(stopped({ gears: some, verdict: "NO_ANSWER" })).toContain("Блок коробки перестав відповідати: це останні числа.");
    const none = gearsOf(...waiting("P", "N", "R", "1", "2", "3", "4", "5"));
    expect(stopped({ gears: none })).toBe("Перевірку зупинено | Натисніть «Повторити», щоб почати її знову.");
    expect(stopped({ gears: none, finding: "NOT_TOLD", verdict: "DONE" })).toBe("Блок сказав не все | Він не каже, яка передача ввімкнена, тож підсумку не буде.");
    expect(stopped({ gears: none, finding: "NOT_TOLD", verdict: "NO_ANSWER" })).toBe("Блок коробки не відповідає | Перевірте кабель і запалювання, тоді повторіть.");
    expect(told("failed")).toBe("Перевірка не почалася | Перевірте кабель і запалювання, тоді повторіть.");
    // Nothing of it goes into the history where nothing was seen.
    expect(keptGears(gearsCheck({ finding: "UNFINISHED", gears: none }), null)).toBeNull();
    expect(plain(endOfGears(keptGears(gearsCheck({ finding: "UNFINISHED", gears: some }), null)))).toBe("перевірено 5 з 8");
    expect(figuresOfGears({ finding: "UNFINISHED", gears: some }).lines.at(-1)?.map(plain)).toEqual(["5 · п’ята", "B і E", "не перевірено"]);
  });

  it("says which codes the two blocks hold, and what is not known as not known", () => {
    const facts = (more: Partial<GearsSnapshot>) => factsOfGears(third(more)).map((one) => plain([one.words, one.note].filter(Boolean).join(": ")));
    expect(facts({})).toEqual(["Кодів у блоці коробки немає", "Кодів у блоці двигуна немає"]);
    expect(facts({ gearboxCodes: ["P2704", "P0730", "P0733", "P0734", "P0735"], engineCodes: null })).toEqual([
      "Кодів у блоці коробки: 5: P2704, P0730, P0733 і ще 2",
      "Коди в блоці двигуна: зчитую…",
    ]);
    expect(facts({ state: "FINISHED", gearboxCodes: null })[0]).toBe("Коди в блоці коробки: блок не каже");
  });

  it("is said in one language at a time", () => {
    const all = (check: GearsSnapshot) => [told(check), ...groupsOf(check).flatMap(({ title, note, rows: of }) => [title, note, ...of.flatMap((row) => [row.words, row.state])])].join(" ");
    act(() => setLanguage("en"));
    expect(told(failed())).toContain("Fourth does not engage | The module asked for it for 14 seconds, and the gearbox stayed in third. Clutch E engages this gear.");
    expect(told(third())).toContain("[NEXT] Hold third: 3 seconds more");
    expect(all(third()) + all(gearsCheck())).not.toMatch(/[а-яіїєґ]/i);
    act(() => setLanguage("ru"));
    expect(told(failed())).toContain("Четвёртая не включается | Блок просил её 14 секунд, коробка оставалась на третьей. Эту передачу включает фрикцион E.");
    expect(all(third()) + all(gearsCheck())).not.toMatch(/[іїєґ]/i);
  });
});
