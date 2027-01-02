import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";
import { App } from "./App";
import { buyingOf } from "./buyingView";
import { endOfChain, factsOf, orderOf, pointsOf, tilesOf, type Point } from "./chainView";
import type { KeptSession, KeptTimingChain, TimingChainSnapshot } from "./contracts.generated";
import { keptChain } from "./course";
import { HEALTHY, STRETCHED_CHAIN } from "./model";
import { PAGES, type PageId } from "./pages";
import { CarSession, type Pace } from "./session";
import { sessionsOf } from "./sessionsView";
import { chained, code, fake, keptOf, kilometres, now, pastTold, read, VIN, type Fake } from "./test/fake";
import { viewOf } from "./view";
import { setLanguage } from "./words";

/** «Ланцюг ГРМ» on the page «Двигун» (ADR-0067; the owner's «Так, будуємо» of 2027-01-02): how far the engine's chain has stretched. */
const QUICK: Pace = { watch: 5, follow: 1, askAgain: 5, askFor: 20, volts: 5, restart: 1 };
let session: CarSession;
/** The engine that has this check has neither of the two of petrol engines. */
const checked = async (more: Parameters<typeof fake>[0] = {}): Promise<Fake> => {
  const car = fake({
    cable: "ADAPTER_DETECTED",
    answers: { PCM: read("PCM", { dtcs: [] }) },
    misfireOffer: () => "NO_CHECK",
    fuelTrimOffer: () => "NO_CHECK",
    chainOffer: () => "READY",
    ...more,
  });
  session = new CarSession(car.core, QUICK);
  render(<App session={session} />);
  await screen.findByText(/прочитано \d+/);
  return car;
};
const holding = (...names: string[]) => ({ answers: { PCM: read("PCM", { dtcs: names.map((name) => code(name)) }) } });
const key = (name: string | RegExp) => screen.getByRole("button", { name });
const menu = (id: PageId) => [...document.querySelectorAll<HTMLElement>(".nav button")][PAGES.findIndex((page) => page.id === id)];
const title = () => document.querySelector(".head h2")?.textContent;
const view = () => document.querySelector(".split .panelhead h3")?.textContent;
const tabs = () => within(screen.getByRole("group", { name: "Перевірки двигуна" })).getAllByRole("button");
const plain = (text: string | null | undefined) => (text ?? "").replaceAll("\u00a0", " ").replaceAll("\u2060", "");
const said = () => plain(document.querySelector(".spdo")?.textContent);
const facts = () => plain(document.querySelector(".gbfacts")?.textContent);
const heads = () => [...document.querySelectorAll(".headbtns button")].map((one) => one.textContent);
const tiles = () => [...document.querySelectorAll(".stats > .stat")].map((one) => plain(["div", "small", "strong"].map((part) => one.querySelector(part)?.textContent).join(" | ")));

/** The engine runs and is still cold: what it is asked for is known, and nothing of the chain is read yet. */
const waiting = (more: Partial<TimingChainSnapshot> = {}) =>
  chained({
    state: "RUNNING",
    verdict: null,
    finding: null,
    stretch: now(null, -1, 7),
    shift: now(null, -6, 10),
    moment: { revs: now(791), coolant: { value: 41, min: 60, max: null, fits: false } },
    hint: "WARM_UP",
    ...more,
  });
const stretched = (more: Partial<TimingChainSnapshot> = {}) => chained({ finding: "STRETCHED", stretch: now(8.8, -1, 7), shift: now(9.2, -6, 10), ...more });
/** A session this computer kept, with the stretch it found and what the blocks counted then. */
const before = (day: number, stretch: number, km: number): KeptSession =>
  keptOf(new Date(2026, 11, day), VIN, "MY10", [], {
    mileage: kilometres({ ABS: km, PCM: km }).readings,
    timingChain: { verdict: "DONE", finding: "GOOD", stretch, shift: stretch + 0.5 },
  });

/** What the quarter says, in one line, without a car to ask. */
const told = (check: TimingChainSnapshot | "failed" | null, points: readonly Point[] = [], isKept = false) => {
  const { big, text, now: moment, facts: since, todo, foot } = orderOf(check, points, isKept);
  const steps = todo.map((one) => [one.title, one.text, ...one.steps].filter(Boolean).join(": "));
  return plain([big, text, moment && `[${moment.title}: ${moment.text}]`, ...since.map((one) => one.join(" ")), ...steps, foot].filter(Boolean).join(" | "));
};

beforeEach(() => {
  window.localStorage.clear();
  act(() => setLanguage("uk"));
});

describe("how far the timing chain has stretched (ADR-0067)", () => {
  it("is the view the page of the engine opens with where the engine has it, and the other two say why they are closed", async () => {
    await checked();
    expect(menu("engine")).not.toHaveClass("closed");
    fireEvent.click(menu("engine"));
    expect([title(), view()]).toEqual(["Двигун", "Ланцюг ГРМ"]);
    expect(tabs().map((one) => [one.textContent, one.getAttribute("aria-pressed")])).toEqual([
      ["Пропускище закрита", "false"],
      ["Сумішще закрита", "false"],
      ["Ланцюг ГРМ", "true"],
    ]);
    fireEvent.click(tabs()[0]);
    const why = within(screen.getByRole("dialog"));
    expect(why.getByRole("heading")).toHaveTextContent("Для цього двигуна такої перевірки немає");
    fireEvent.click(why.getByRole("button", { name: "Закрити" }));
    expect(view()).toBe("Ланцюг ГРМ");
  });

  it.each([
    ["NO_CHECK", "Для цього двигуна таких перевірок немає", /розтягнення ланцюга ГРМ — дизель 2\.0/],
    ["NOT_IN_DATA", "Перевірки ланцюга ГРМ у даних ще немає", /старші за програму/],
  ] as const)("is closed with the whole page where the engine has none of the three, and says why: %s", async (offer, head, words) => {
    const car = await checked({ chainOffer: () => offer });
    expect(menu("engine")).toHaveClass("closed");
    fireEvent.click(menu("engine"));
    const why = within(screen.getByRole("dialog"));
    expect(why.getByRole("heading")).toHaveTextContent(head);
    expect(why.getByText(words)).toBeVisible();
    fireEvent.click(why.getByRole("button", { name: "Закрити" }));
    // The keys of the pages pass over it.
    fireEvent.click(menu("stopstart"));
    expect(heads()).toEqual(["← Акумулятор", "Коробка передач →"]);
    expect(car.asked).not.toContain("chain");
  });

  it("waits for a warm engine, and tells what it found the moment the numbers are read", async () => {
    const car = await checked({ chain: waiting({ isKnown: null, software: null }) });
    fireEvent.click(menu("engine"));
    await waitFor(() => expect(said()).toContain("Прогрійте двигун"));
    expect(said()).toBe(
      "ПідсумокЗупинитиПрогрійте двигунЗараз 41 °C, а треба від 60 °C.Двигун нехай працюєавто стоїть на місці" +
        "Далі DX зробить самЧисло правильне лише на прогрітому двигуні. Щойно стане 60 °C, DX його зчитає.",
    );
    expect(tiles()).toEqual([
      "Оберти | двигун працює | 791 об/хв",
      "Двигун | ✗треба від 60 °C | 41 °C",
      "Пробіг | за блоками авто | 150 134 км",
      "Минулого разу | ще не міряли | —",
    ]);
    expect(document.querySelector(".stat.now .eyebrow")).toHaveTextContent("Двигун");
    expect(facts()).toBe("Програму двигуна ще не названоїї називає блок двигунаКодів про фази ГРМ немаєу блоці двигуна");
    // Its limits stand from the first, and no number before it was read.
    expect([...document.querySelectorAll(".chone")].map((one) => plain([...one.querySelectorAll(".chline p, strong, .sr")].map((part) => part.textContent).join(" | ")))).toEqual([
      "Розтягнення ланцюганорма від −1° до 7° | —",
      "Зсув розподільного валанорма від −6° до 10°, далі поршень може дістати клапан | —",
    ]);
    expect(document.querySelector(".charea.none")).toHaveTextContent("Це буде перше вимірювання. Після другого тут буде видно, чи ланцюг розтягується далі.");
    car.set({ chain: chained() });
    await waitFor(() => expect(said()).toContain("Ланцюг у нормі"));
    expect(said()).toBe(
      "ПідсумокПовторитиЛанцюг у норміРозтягнувся на 3,4°, а дозволено до 7°. Міняти його не треба." +
        "Коли перевірити зновуПід час наступної заміни оливи: так буде видно, чи він розтягується далі.Звіт перевіркиПідсумок збережено в історії сесій.",
    );
    expect(document.querySelector(".chbig")).toHaveTextContent("3,4°");
    expect(facts()).toContain("Програму двигуна розпізнановідомо, де в ній ці числа");
    expect(document.querySelector(".charea.none")).toHaveTextContent("Це перше вимірювання.");
  });

  it("shows how it has grown since the sessions before, by their days and kilometres", async () => {
    await checked({ history: { kept: true, sessions: [before(20, 3.0, 149_000), before(8, 2.6, 141_000)], unreadable: 0 } });
    fireEvent.click(menu("engine"));
    await waitFor(() => expect(document.querySelectorAll(".chdays li")).toHaveLength(3));
    await waitFor(() => expect(said()).toContain("Ланцюг у нормі"));
    expect([...document.querySelectorAll(".chdays li")].map((one) => plain([...one.childNodes].map((part) => part.textContent).join(" ")))).toEqual([
      expect.stringMatching(/^2,6° 2,6°, {2}8 \S+ \d{4} 141 000 км$/),
      expect.stringMatching(/^3,0° 3,0°, {2}20 \S+ \d{4} 149 000 км$/),
      "3,4° 3,4°,  Сьогодні 150 134 км",
    ]);
    expect(said()).toContain("З минулого разу+0,4° за 1 134 км");
    expect(tiles()[3]).toMatch(/^Минулого разу \| 20 \S+ \d{4} \| 3,0°$/);
    expect(document.querySelector(".charea.none")).toBeNull();
    // The limit stands on the chart, and every point under it.
    expect(document.querySelector(".chlimitsay")).toHaveTextContent("межа 7°");
    expect(document.querySelectorAll(".chdot")).toHaveLength(3);
    expect(document.querySelectorAll(".chdot.bad")).toHaveLength(0);
  });

  it("says that a stretched one is to be replaced, and is told of in the history and in the report", async () => {
    await checked({ chain: stretched(), ...holding("P0016-00") });
    fireEvent.click(menu("engine"));
    await waitFor(() => expect(said()).toContain("Ланцюг розтягнувся"));
    expect(said()).toBe(
      "ПідсумокПовторитиЛанцюг розтягнувсяНа 8,8°, а дозволено до 7°. Поршні клапанів поки не дістають." +
        "Що робитиЩе не міняли? Час замінити ланцюг ГРМ у зборі.Міняли нещодавно? Покажіть звіт тому, хто це робив.Звіт перевіркиПідсумок збережено в історії сесій.",
    );
    expect(document.querySelector(".chwheel")).toHaveClass("bad");
    expect([...document.querySelectorAll(".chone")].map((one) => [one.classList.contains("bad"), one.querySelector(".sr")?.textContent])).toEqual([
      [true, "за межею"],
      [false, "у нормі"],
    ]);
    expect(facts()).toContain("Є код P0016положення валів не збігаються");
    fireEvent.click(key("Звіт перевірки"));
    const report = screen.getByRole("dialog");
    expect(plain(report.textContent)).toContain("Ланцюг ГРМ: ланцюг розтягнувся на 8,8°.");
    expect([...report.querySelectorAll("tr")].slice(-2).map((row) => plain([...row.children].map((cell) => cell.textContent).join(" ")))).toEqual([
      "Розтягнення ланцюга 8,8°",
      "Зсув розподільного вала 9,2°",
    ]);
    fireEvent.click(within(report).getByRole("button", { name: "Закрити" }));
    fireEvent.click(menu("sessions"));
    fireEvent.click((await screen.findAllByRole("button", { name: /^Деталі/ }))[0]);
    const row = Object.fromEntries([...document.querySelectorAll(".bfacts dt")].map((dt) => [dt.textContent, plain(dt.nextElementSibling?.textContent)]));
    expect(row).toMatchObject({ "Ланцюг ГРМ": "ланцюг розтягнувся на 8,8°", "Що зроблено": expect.stringMatching(/ланцюг ГРМ$/) as unknown });
  });

  it("tells a stretched one from a sound one by more than its colour: its slack, its cross and the shape of its point", async () => {
    const history = { kept: true, sessions: [before(20, 6.1, 149_000)], unreadable: 0 };
    const signs = () => ["chwas", "chwheel.bad .chhand", "chone .spmark.bad", "chdot.bad"].map((one) => document.querySelectorAll(`.${one}`).length);
    await checked({ history, chain: stretched() });
    fireEvent.click(menu("engine"));
    await waitFor(() => expect(document.querySelectorAll(".chdot")).toHaveLength(2));
    await waitFor(() => expect(said()).toContain("Ланцюг розтягнувся"));
    expect(signs()).toEqual([1, 1, 1, 1]);
    cleanup();
    await checked({ history });
    fireEvent.click(menu("engine"));
    await waitFor(() => expect(said()).toContain("Ланцюг у нормі"));
    expect(signs()).toEqual([0, 0, 0, 0]);
  });

  it("is one key from a code of the shafts' places, and the way back is to that code", async () => {
    await checked(holding("P0016-76", "P0011-00"));
    fireEvent.click(menu("faults"));
    const row = screen.getByText(/^P0016-76 in English/).closest("button") as HTMLElement;
    fireEvent.click(row);
    const beside = within(document.querySelector(".lvlook") as HTMLElement);
    expect(beside.getByRole("heading")).toHaveTextContent("Перевірка до коду");
    expect(beside.getByText("Покаже, на скільки градусів розтягнувся ланцюг і чи час його міняти.")).toBeVisible();
    // Another code of the valve gear is of other things as well, and leads nowhere by itself.
    expect(screen.getByText("P0011-00").closest("tr")?.querySelector("button")).toBeNull();
    fireEvent.click(beside.getByRole("button", { name: "Ланцюг ГРМ" }));
    expect(view()).toBe("Ланцюг ГРМ");
    fireEvent.click(key("← Повернутися до несправностей"));
    expect(screen.getByText(/^P0016-76 in English/).closest("button")).toHaveAttribute("aria-expanded", "true");
  });

  it("does not lead from that code to an engine that has no such check", async () => {
    await checked({ chainOffer: () => "NO_CHECK", ...holding("P0016-76") });
    fireEvent.click(menu("faults"));
    expect(screen.getByText(/^P0016-76 in English/).closest("button")).toBeNull();
  });

  it("stands among the engine's checks that have something to show, each begun as its view is opened and ended as it is left", async () => {
    const car = await checked({ misfireOffer: () => "READY", fuelTrimOffer: () => "READY", chain: waiting() });
    fireEvent.click(menu("engine"));
    expect(view()).toBe("Пропуски запалювання");
    await waitFor(() => expect(car.asked).toContain("misfires"));
    fireEvent.click(tabs()[2]);
    await waitFor(() => expect(car.asked).toContain("chain"));
    expect([view(), car.asked.includes("misfires stop")]).toEqual(["Ланцюг ГРМ", true]);
    fireEvent.click(tabs()[1]);
    await waitFor(() => expect(car.asked).toContain("chain stop"));
    expect(view()).toBe("Паливна суміш");
    // The page is found again as it was left.
    fireEvent.click(menu("faults"));
    fireEvent.click(menu("engine"));
    expect(view()).toBe("Паливна суміш");
  });

  it("is a topic of the report before buying for this engine alone: measured, past its limit, or still to be measured", async () => {
    await checked({ past: pastTold() });
    const topic = (more: Partial<ReturnType<CarSession["getState"]>> = {}) => {
      const state = { ...session.getState(), past: pastTold(), ...more };
      const its = buyingOf(state, viewOf(state)!).topics.filter(({ name }) => name === "Ланцюг ГРМ");
      return its.map(({ says, words, todo }) => plain([says, words, todo].filter(Boolean).join(" | ")));
    };
    expect(topic({ chain: null })).toEqual(["BLIND | Ще не виміряно, наскільки він розтягнувся. | Відкрийте «Двигун», заведіть і прогрійте авто: DX виміряє сам."]);
    expect(topic({ chain: chained() })).toEqual(["FINE | У нормі: розтягнення 3,4°."]);
    expect(topic({ chain: stretched() })).toEqual(["ASK | Розтягнувся на 8,8°: час міняти. | Спитайте, чи його міняли, і врахуйте заміну в ціні."]);
    // What was measured is not lost where the next try was broken off.
    expect(topic({ chain: waiting(), chainBefore: keptChain(stretched(), null) })).toEqual(["ASK | Розтягнувся на 8,8°: час міняти. | Спитайте, чи його міняли, і врахуйте заміну в ціні."]);
    expect(topic({ chainOffer: "NO_CHECK" })).toEqual([]);
  });

  it("has a made-up past on the digital model, short of what its engine tells now", async () => {
    const car = fake({ misfireOffer: () => "NO_CHECK", fuelTrimOffer: () => "NO_CHECK", chainOffer: () => "READY" });
    session = new CarSession(car.core, QUICK);
    render(<App session={session} />);
    fireEvent.click(await screen.findByRole("button", { name: "Цифрова модель" }));
    fireEvent.click(await screen.findByRole("button", { name: "Discovery 4" }));
    await waitFor(() => expect(session.getState().model?.shows?.chain).toBe(true));
    const trouble = await screen.findByRole("radio", { name: /^Розтягнутий ланцюг ГРМ/ });
    expect(trouble).toBeEnabled();
    fireEvent.click(await screen.findByRole("button", { name: "Увімкнути запалювання" }));
    await screen.findByText(/прочитано \d+/);
    const past = (scenario: number, chain: TimingChainSnapshot) => {
      const state = { ...session.getState(), model: { ...session.getState().model!, scenario }, chain };
      return pointsOf(sessionsOf(state, viewOf(state)!)).map(({ value }) => value);
    };
    expect(past(HEALTHY, chained())).toEqual([2.6, 3.0, 3.4]);
    expect(past(STRETCHED_CHAIN, stretched())).toEqual([4.9, 6.1, 8.8]);
  });
});

describe("what is said of the chain", () => {
  it("asks for one thing at a time until the numbers are read", () => {
    expect(told(null)).toBe("Зчитую…");
    // Before the engine has said a word nothing is asked of the person.
    const silent = { revs: now(null), coolant: now(null, 60) };
    expect(told(waiting({ hint: "HOLD", moment: silent, isKnown: null }))).toBe("Питаю двигун, яка в нього програма і чи він прогрітий.");
    expect(told(waiting({ hint: "START_THE_ENGINE", moment: { revs: now(0), coolant: { value: 18, min: 60, max: null, fits: false } } }))).toBe(
      "Заведіть двигун | Розтягнення видно, лише коли двигун працює й прогрітий. | [Двигун нехай працює: авто стоїть на місці] | " +
        "Далі DX зробить сам: Число правильне лише на прогрітому двигуні. Щойно стане 60 °C, DX його зчитає.",
    );
    expect(told(waiting({ hint: "HOLD", moment: { revs: now(780), coolant: now(74, 60) } }))).toBe(
      "Ще кілька секунд | Двигун прогрітий. DX дасть йому попрацювати десять секунд і зчитає числа. | [Двигун нехай працює: авто стоїть на місці]",
    );
  });

  it("says what each end of the check means, and what to do with it", () => {
    expect(told(chained({ stretch: now(-0.3, -1, 7) }), [], true)).toBe(
      "Ланцюг у нормі | Ланцюг не розтягнувся: −0,3°, а норма від −1° до 7°. Міняти його не треба. | " +
        "Коли перевірити знову: Під час наступної заміни оливи: так буде видно, чи він розтягується далі. | Підсумок збережено в історії сесій.",
    );
    expect(told(chained({ finding: "VALVES", stretch: now(8.1, -1, 7), shift: now(10.4, -6, 10) }))).toBe(
      "Заглушіть двигун | Розподільний вал зсунувся на 10,4°, а норма від −6° до 10°. Поршень може дістати клапан. | " +
        "Що робити: Не заводьте його, доки ланцюг не перевірять.: Ще не міняли? Замініть ланцюг ГРМ у зборі.: Міняли нещодавно? Покажіть звіт тому, хто це робив.",
    );
    expect(told(chained({ finding: "SET_WRONG", stretch: now(-2.2, -1, 7), shift: now(-1.9, -6, 10) }))).toBe(
      "Вал стоїть не так, як має | Розтягнення −2,2°, а норма від −1° до 7°. | Що робити: Ще не міняли? Замініть ланцюг ГРМ у зборі.: Міняли нещодавно? Покажіть звіт тому, хто це робив.",
    );
    const none = { stretch: now(null, -1, 7), shift: now(null, -6, 10) };
    expect(told(chained({ finding: "NOT_BELIEVABLE", ...none }))).toBe(
      "Числам вірити не можна | Двигун відповів, але стояти так його вали не можуть. | Що робити: Натисніть «Повторити».: Вийде те саме? Покажіть звіт майстрові.",
    );
    expect(told(chained({ finding: "UNKNOWN_SOFTWARE", isKnown: false, ...none }), [], true)).toBe(
      "Програми двигуна немає в даних | Двигун називає її TEST-14C204-AA. Де в ній лежать ці числа, невідомо, а вгадувати DX не буде. | " +
        "Що можна зробити: Дізнайтеся, чи є для цього двигуна новіша програма: можливо, її DX уже знає.",
    );
    expect(told(chained({ finding: "NOT_TOLD", ...none }))).toBe("Двигун не дав цих чисел | Блок двигуна відповідає, але розтягнення ланцюга не показує.");
    expect(told(chained({ verdict: "NO_ANSWER", finding: null, ...none }))).toBe("Авто не відповідає | Перевірте кабель і запалювання, тоді повторіть.");
    expect(told(chained({ verdict: "ENDED", finding: null, ...none }))).toBe("Перевірку зупинено | Натисніть «Повторити», щоб почати її знову.");
    expect(told("failed")).toBe("Перевірка не почалася | Перевірте кабель і запалювання, тоді повторіть.");
  });

  it("keeps the last stretch that was read, and not a try that came to nothing", () => {
    const earlier: KeptTimingChain = { verdict: "DONE", finding: "GOOD", stretch: 3.0, shift: 3.5 };
    expect(keptChain(chained({ finding: "UNKNOWN_SOFTWARE", stretch: now(null, -1, 7), shift: now(null, -6, 10) }), earlier)).toBe(earlier);
    expect(keptChain(chained(), earlier)).toEqual({ verdict: "DONE", finding: "GOOD", stretch: 3.4, shift: 4.1 });
    expect(endOfChain(keptChain(chained(), null))).toBe("у нормі, розтягнення 3,4°");
    expect(endOfChain({ verdict: "DONE", finding: "NOT_BELIEVABLE", stretch: 41, shift: 3 })).toBeNull();
  });

  it("does not say that there are no codes of the valve gear where there is one of another kind, or none was read", async () => {
    await checked(holding("P0011-00"));
    const state = session.getState();
    const lines = factsOf(chained(), state, viewOf(state)!).map(({ mark, words, note }) => [mark, words, note]);
    expect(lines[1]).toEqual(["WARN", "Є код P0011", "P0011-00 in English"]);
    expect(factsOf(chained({ isKnown: false }), state, viewOf(state)!)[0]).toEqual({ mark: "WARN", words: "Програми двигуна немає в даних", note: "TEST-14C204-AA" });
  });

  it("is said in one language at a time", async () => {
    await checked();
    const point = { day: "1", km: 149_000, unit: "km", value: 3.0, isNow: false };
    const grown = [point, { ...point, km: 158_500, value: 3.4, isNow: true }];
    act(() => setLanguage("en"));
    expect(told(chained(), grown, true)).toBe(
      "The chain is fine | It has stretched by 3.4°, and up to 7° is allowed. It does not need replacing. | Since last time +0.4° in 9,500 km | " +
        "When to check again: At the next oil change: then you will see whether it goes on stretching. | The result is kept in the session history.",
    );
    const state = session.getState();
    expect(tilesOf(chained(), state, viewOf(state)!, grown).map(({ title: name, figure, words }) => plain(`${name} ${figure} ${words}`))).toEqual([
      "Engine speed 791 rpm engine running",
      "Engine 74 °C needs 60 °C or more",
      "Mileage 150,134 km by the car’s modules",
      "Last time 3.0° 1",
    ]);
    act(() => setLanguage("ru"));
    expect(told(stretched())).toBe(
      "Цепь растянулась | На 8,8°, а допускается до 7°. Поршни до клапанов пока не достают. | " +
        "Что делать: Ещё не меняли? Пора заменить цепь ГРМ в сборе.: Меняли недавно? Покажите отчёт тому, кто это делал.",
    );
  });
});
