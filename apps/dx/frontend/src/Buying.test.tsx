import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { App } from "./App";
import { buyingOf, type Buying } from "./buyingView";
import type { CarPastReading, CarPastSnapshot } from "./contracts.generated";
import { CarSession, type Pace, type SessionState } from "./session";
import { block, BLOCKS, charge, batteryRead, code, crashed, crashesTold, fake, kept, kilometres, pastTold, read, VIN, type Fake } from "./test/fake";
import { unbroken } from "./trialView";
import { viewOf } from "./view";
import { setLanguage } from "./words";

/** «Перед купівлею», the second paper of the report's window (ADR-0062; the owner's «Так, будуємо» of 2026-12-31). */
const QUICK: Pace = { watch: 5, follow: 1, askAgain: 5, askFor: 20, volts: 5, restart: 1 };
let session: CarSession;
/** A car whose panel, gearbox and body answer too. */
const CAR = [...BLOCKS, block("IPC"), block("TCM"), block("BCM"), block("RCM")];
const answers = Object.fromEntries(["ABS", "PCM", "IPC", "TCM", "BCM", "RCM"].map((id) => [id, read(id)]));
const checked = async (more: Parameters<typeof fake>[0] = {}): Promise<Fake> => {
  const car = fake({ cable: "ADAPTER_DETECTED", edition: "PROFESSIONAL", blocks: CAR, answers, mileage: kilometres({ IPC: 118_000, TCM: 118_000, BCM: 118_000, ABS: 118_000 }), ...more });
  session = new CarSession(car.core, QUICK);
  render(<App session={session} />);
  await screen.findByText(/прочитано \d+/);
  return car;
};
const plain = (text: string | null | undefined) => (text ?? "").replaceAll("\u00a0", " ").replaceAll("\u2060", "");
const dialog = () => screen.getByRole("dialog");
const inWindow = (name: string | RegExp) => within(dialog()).getByRole("button", { name });
const open = () => {
  if (screen.queryByRole("dialog") === null) fireEvent.click(screen.getByRole("button", { name: "Звіт перевірки" }));
  fireEvent.click(inWindow("Перед купівлею"));
};
const papers = () => document.querySelectorAll(".sheet.buy").length;
const asked = (car: Fake, what: string) => car.asked.filter((one) => one === what).length;
const count = (kind: CarPastReading["kind"], number: number, ecuFamily = "PCM"): CarPastReading => ({ ecuFamily, kind, read: "TOLD", number });

/** What the paper says, topic by topic, of the car as it was checked and with what a case changes in it. */
const paper = (more: Partial<SessionState> = {}): Buying => {
  const state = { ...session.getState(), past: pastTold(), crashes: crashesTold(), ...more };
  const view = viewOf(state);
  if (view === null) throw new Error("no car");
  return buyingOf(state, view);
};
const said = (its: Buying, name: RegExp) => {
  const topic = its.topics.find((one) => name.test(one.name));
  return plain([topic?.says, topic?.words, topic?.todo].filter(Boolean).join(" | "));
};
const past = (readings: CarPastReading[], more: Partial<CarPastSnapshot> = {}) => ({ past: pastTold({ readings, ...more }) });

beforeEach(() => {
  window.localStorage.clear();
  act(() => setLanguage("uk"));
});
afterEach(() => vi.restoreAllMocks());

describe("the report before buying (ADR-0062)", () => {
  it("reads what it is made of when it is first opened, once, and shows no half of itself before", async () => {
    const car = await checked({ past: pastTold({ state: "RUNNING", asked: 2, planned: 5 }) });
    // The other paper needs nothing more of the car.
    fireEvent.click(screen.getByRole("button", { name: "Звіт перевірки" }));
    expect([asked(car, "past"), asked(car, "crashes")]).toEqual([0, 0]);
    open();
    await waitFor(() => expect(within(dialog()).getByRole("progressbar")).toHaveTextContent("Читаю пам’ять блоків: 2 з 5"));
    expect(papers()).toBe(0);
    expect(inWindow("Друк / зберегти PDF")).toBeDisabled();
    // Whose paper it is stands from the first.
    expect(plain(document.querySelector(".bycar")?.textContent)).toMatch(/відповіли блоки: 7 з 9Перевірка перед купівлеюLand Rover Discovery 4 · 5,0 V8 бензин · 2011VINSALLAAA43AA000000На панелі приладів118 000 км$/);
    car.set({ past: pastTold() });
    await waitFor(() => expect(papers()).toBe(2));
    expect(inWindow("Друк / зберегти PDF")).toBeEnabled();
    expect([...document.querySelectorAll(".bysums .stat")].map((one) => plain(one.textContent))).toEqual([
      "Про що спитати0нічого особливого",
      "Без зауважень7за пам’яттю блоків",
      "Авто не каже1спитайте продавця",
    ]);
    // From one paper to the other and back the car is asked nothing.
    fireEvent.click(inWindow("Звіт перевірки"));
    expect([papers(), document.querySelector(".report h3")?.textContent?.startsWith("Звіт сесії")]).toEqual([0, true]);
    fireEvent.click(inWindow("Перед купівлею"));
    expect(papers()).toBe(2);
    expect([asked(car, "past"), asked(car, "crashes")]).toEqual([1, 1]);
    expect(car.requests.pasts).toEqual([{ context: expect.objectContaining({ vehicleProgram: "L319" }) as unknown, vin: VIN }]);
  });

  it("is of Professional: whoever has what is free is told what it gives, and the car is asked nothing (2026-12-31)", async () => {
    const car = await checked({ edition: "FREE" });
    open();
    expect(within(dialog()).getByText(/^Цей звіт — у Pro\./)).toBeVisible();
    expect([papers(), asked(car, "past"), asked(car, "crashes")]).toEqual([0, 0, 0]);
    expect(within(dialog()).queryByRole("button", { name: "Друк / зберегти PDF" })).toBeNull();
    // From the window about Pro the report comes back as it was left.
    fireEvent.click(inWindow("Перейти на Pro"));
    expect(within(dialog()).getByText("Що дає перехід на Pro")).toBeVisible();
    expect(within(dialog()).getByRole("row", { name: "Звіт перед купівлею — ✓" })).toBeVisible();
    fireEvent.click(inWindow("Закрити"));
    expect(inWindow("Перед купівлею")).toHaveAttribute("aria-pressed", "true");
    // The report of the check is everybody's.
    fireEvent.click(inWindow("Звіт перевірки"));
    expect(inWindow("Друк / зберегти PDF")).toBeEnabled();
    fireEvent.click(inWindow("Закрити"));
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("is open to everybody on the digital model", async () => {
    const car = fake({ blocks: CAR, answers });
    session = new CarSession(car.core, QUICK);
    render(<App session={session} />);
    fireEvent.click(await screen.findByRole("button", { name: "Цифрова модель" }));
    fireEvent.click(await screen.findByRole("button", { name: "Discovery 4" }));
    fireEvent.click(await screen.findByRole("button", { name: "Увімкнути запалювання" }));
    await screen.findByText(/прочитано \d+/);
    open();
    await waitFor(() => expect(papers()).toBe(2));
  });

  it("says that nothing was heard, and asks again on a press", async () => {
    const deaf = pastTold({ readings: [{ ecuFamily: "PCM", kind: "ERASED_KILOMETRES", read: "NO_ANSWER", number: null }], numbers: [{ ecuFamily: "PCM", carNumber: "UNTOLD", other: null }] });
    const car = await checked({ past: deaf });
    open();
    expect(await within(dialog()).findByText(/Пам’ять блоків прочитати не вдалося/)).toBeVisible();
    expect([papers(), asked(car, "past")]).toEqual([0, 1]);
    car.set({ past: pastTold() });
    fireEvent.click(inWindow("Повторити"));
    await waitFor(() => expect(papers()).toBe(2));
    expect(asked(car, "past")).toBe(2);
  });

  it("is made without what the data have no way to ask", async () => {
    const none = { category: "UNSUPPORTED_VEHICLE_PROFILE" as const, message: "", technicalDetails: null, stage: "PREPARATION" as const };
    await checked({ past: pastTold({ state: "IDLE", asked: 0, planned: 0, readings: [], numbers: [], error: none }) });
    open();
    await waitFor(() => expect(papers()).toBe(2));
    expect(plain(dialog().textContent)).toContain("Коли їх стирали, авто не каже.");
  });

  it("begins the reading by itself once the cable is back in the car", async () => {
    const car = await checked({ past: pastTold({ state: "RUNNING" }) });
    open();
    await waitFor(() => expect(asked(car, "past")).toBe(1));
    car.set({ cable: "NO_ADAPTER" });
    expect(await within(dialog()).findByText(/Під’єднайте кабель до авто й увімкніть запалювання: читання почнеться саме\./)).toBeVisible();
    expect(papers()).toBe(0);
    car.set({ cable: "ADAPTER_DETECTED", past: pastTold(), link: 2 });
    await waitFor(() => expect(papers()).toBe(2));
    expect(asked(car, "past")).toBe(2);
  });

  it("goes to the printer under a name of its own", async () => {
    await checked();
    const names: string[] = [];
    vi.spyOn(window, "print").mockImplementation(() => {
      names.push(document.title);
      window.dispatchEvent(new Event("afterprint"));
    });
    open();
    await waitFor(() => expect(papers()).toBe(2));
    fireEvent.click(inWindow("Друк / зберегти PDF"));
    fireEvent.click(inWindow("Звіт перевірки"));
    fireEvent.click(inWindow("Друк / зберегти PDF"));
    expect(names).toEqual([
      expect.stringMatching(/^Перевірка перед купівлею, Land Rover Discovery 4 2011, \d+ \S+ \d{4}$/),
      expect.stringMatching(/^Звіт перевірки, Land Rover Discovery 4 2011, \d+ \S+ \d{4}$/),
    ]);
    expect(document.title).toBe("ProwlOne DX");
  });

  it("asks before another block's word on a crash goes into the file for us", async () => {
    await checked({ crashOffer: () => "NO_CHECK", past: pastTold({ readings: [count("CRASH", 1, "TCM")] }) });
    fireEvent.click(screen.getByRole("button", { name: "Звіт перевірки" }));
    expect(within(dialog()).queryByRole("checkbox")).toBeNull();
    open();
    await waitFor(() => expect(papers()).toBe(2));
    expect(within(dialog()).getByRole("checkbox", { name: /Додати у файл сесії запис про аварію/ })).not.toBeChecked();
  });

  it("puts what the car has truly gone over what its panel shows", async () => {
    await checked({ records: [kept("PCM", "P0087-00", 9, 0)], answers: { ...answers, PCM: read("PCM", { dtcs: [code("P0087-00")] }) } });
    const its = paper({
      mileage: kilometres({ IPC: 118_000, TCM: 163_240, BCM: 163_240, ABS: 118_000 }),
      crashes: crashesTold({ records: ["READ", "NOTHING"], crashes: [crashed({ odometer: 141_870 })] }),
      ...past([count("ERASED_KILOMETRES", 14), count("ERASED_WARM_UPS", 2), count("OIL_KILOMETRES", 8_420), count("SERVICE_KILOMETRES", 17_580)]),
    });
    expect(said(its, /^Пробіг$/)).toBe("ASK | На панелі приладів 118 000 км, а коробка передач і блок керування кузовом пам’ятають 163 240 км. | Спитайте, чи міняли панель приладів, і попросіть папери про пробіг.");
    expect(said(its, /^Аварія$/)).toBe(
      "ASK | Удар спереду ліворуч на 141 870 км: за 0,12 с швидкість змінилася на 31 км/год, спрацювали подушки й паски. | Перевірте, чи замінено подушки, паски й сам блок подушок.",
    );
    expect(said(its, /Стирання/)).toBe(
      "ASK | Коди стерто 14 км тому, двигун відтоді прогрівали 2 рази. За цей час уже записано 1 код. | Інші могли ще не повернутися: перевірте авто знову після довгої пробної поїздки.",
    );
    // What was so long ago stands so: what the panel showed then nobody knows, once it does not agree with the rest of the car.
    expect(its.happenings.map(({ when, words, place }) => plain(`${place} ${when}: ${words}`))).toEqual([
      "AHEAD 163 240 км: Стільки нараховано в блоках: коробка передач і блок керування кузовом",
      "AHEAD 150 125 км: Записано несправність: P0087-00 in English",
      "AHEAD 141 870 км: Удар спереду ліворуч, спрацювали подушки й паски",
      "NOW 118 000 км: На панелі приладів зараз",
      "BEFORE 14 км тому: Стерто коди несправностей",
      "BEFORE 8 420 км тому: Замінено оливу двигуна",
    ]);
    expect(its.mileages.map((row) => row.map(plain))).toEqual([
      ["Панель приладів", "118 000 км", "—"],
      ["Коробка передач", "163 240 км", "+45 240 км"],
      ["Блок керування кузовом", "163 240 км", "+45 240 км"],
      ["ABS", "118 000 км", "0"],
    ]);
  });

  it("gives the kilometres of an erasing where the panel agrees with the rest of the car", async () => {
    await checked();
    const its = paper();
    expect(its.happenings.map(({ when, words, place }) => plain(`${place} ${when}: ${words}`))).toEqual([
      "NOW 118 000 км: На панелі приладів зараз",
      "BEFORE 109 580 км: Замінено оливу двигуна",
      "BEFORE 96 540 км: Стерто коди несправностей",
    ]);
    expect(its.isAhead).toBe(false);
  });

  it("tells the kilometres by what the blocks hold", async () => {
    await checked();
    const says = (held: Record<string, number>, more: Partial<SessionState> = {}) => said(paper({ mileage: kilometres(held), ...more }), /^Пробіг$/);
    expect(says({ IPC: 118_000, TCM: 118_000, BCM: 117_950, ABS: 118_000 })).toBe("FINE | На панелі приладів 118 000 км. Пробіг ще в 3 блоках з цим сходиться, і жоден запис не випереджає панель.");
    expect(says({ IPC: 118_000, TCM: 163_240 })).toBe("ASK | На панелі приладів 118 000 км, а в блоці «Коробка передач» 163 240 км. | Спитайте, чи міняли панель приладів, і попросіть папери про пробіг.");
    // A block fitted later has begun its count anew.
    expect(says({ IPC: 118_000, TCM: 30_000, BCM: 118_000 })).toBe("ASK | На панелі приладів 118 000 км, а в блоці «Коробка передач» лише 30 000 км: його могли поставити пізніше. | Спитайте, чи його міняли й чому.");
    expect(says({ IPC: 118_000 })).toBe("BLIND | На панелі приладів 118 000 км. Порівняти нема з чим: інші блоки пробігу не назвали. | Попросіть папери про пробіг.");
    expect(says({ TCM: 118_000, BCM: 118_000 })).toBe("BLIND | Панель приладів свого числа не дала, а в інших блоках 118 000 км. | Звірте його з тим, що на панелі.");
    expect(says({})).toBe("BLIND | Жоден блок не назвав пробігу. | Звірте панель приладів із сервісною книжкою.");
    // Nothing counts farther, and yet something was written down farther on.
    const hit = { crashes: crashesTold({ records: ["READ", "NOTHING"], crashes: [crashed({ odometer: 141_870 })] }) };
    expect(says({ IPC: 118_000, TCM: 118_000 }, hit)).toBe("ASK | На панелі приладів 118 000 км, а удар записано на 141 870 км. | Спитайте, чи міняли панель приладів, і попросіть папери про пробіг.");
  });

  it("tells of a crash only what some block has said of it", async () => {
    await checked();
    const says = (more: Partial<SessionState>) => said(paper(more), /^Аварі/);
    const none = { crashes: null, crashOffer: "NO_CHECK" as const };
    expect(says({})).toBe("FINE | Блок подушок не записав жодної, і номер авто в ньому збігається.");
    expect(says({ crashes: crashesTold({ carNumber: "ANOTHER" }) })).toBe("ASK | Блок подушок від іншого авто: про аварії цього він не знає. | Спитайте, чому блок міняли: так роблять і після аварії.");
    expect(says({ ...none, ...past([count("CRASH", 1, "TCM")]) })).toBe("ASK | Про удар пам’ятає блок «Коробка передач». Подробиць авто не дало. | Огляньте кузов і спитайте про ремонт.");
    expect(says({ ...none, ...past([count("CRASHES", 2, "RCM")]) })).toBe("ASK | Лічильник ударів у блоці «Подушки безпеки»: 2. Подробиць авто не дало. | Огляньте кузов і спитайте про ремонт.");
    expect(says({ ...none, ...past([count("CRASHES", 0, "RCM")]) })).toBe("FINE | Лічильник ударів у блоці «Подушки безпеки» порожній. Подробиць удару це авто не записує.");
    // A block that says it holds no crash proves nothing: what its word means after a repair is not known.
    expect(says({ ...none, ...past([count("CRASH", 0, "TCM")]) })).toBe("BLIND | Подробиць удару це авто не записує. | Огляньте кузов і спитайте про ремонт.");
    expect(says({ crashes: crashesTold({ records: ["NO_ANSWER", "NO_ANSWER"] }) })).toBe("BLIND | Блок подушок не відповів. | Огляньте кузов і спитайте про ремонт.");
  });

  it("tells of the erasing by its latest, and by the engine's own tests where nobody counts it", async () => {
    await checked();
    const says = (readings: CarPastReading[], more: Partial<CarPastSnapshot> = {}) => said(paper(past(readings, more)), /Стирання/);
    const again = "Перевірте авто ще раз після довгої пробної поїздки.";
    expect(says([count("ERASED_KILOMETRES", 21_460), count("ERASED_KILOMETRES", 3_100, "TCM")])).toBe("FINE | Востаннє коди стирали 3 100 км тому.");
    expect(says([count("ERASED_KILOMETRES", 65_535)])).toBe("FINE | Коди не стирали щонайменше 65 535 км.");
    expect(says([count("ERASED_KILOMETRES", 0), count("ERASED_WARM_UPS", 0)])).toMatch(/^ASK \| Коди стерто щойно: авто відтоді не проїхало й кілометра\. \| Вони могли ще не повернутися/);
    expect(says([], { ownTests: { done: 5, left: 3 } })).toBe(`ASK | Двигун ще не закінчив 3 із 8 власних перевірок: так буває після стирання кодів або від’єднання акумулятора. | ${again}`);
    expect(says([], { ownTests: { done: 8, left: 0 } })).toMatch(/^FINE \| Двигун закінчив усі власні перевірки\./);
    expect(says([])).toBe(`BLIND | Коли їх стирали, авто не каже. | ${again}`);
  });

  it("says what two codes are called alike once", async () => {
    const called = (name: string, text: string) => code(name, "09", { descriptionTexts: { ukr: text } });
    const first = [called("C0051-62", "Датчик А"), called("C0051-04", "Датчик А")];
    const says = async (dtcs: ReturnType<typeof code>[]) => {
      cleanup();
      await checked({ answers: { ...answers, ABS: read("ABS", { dtcs }) } });
      return said(paper(), /^Несправності$/);
    };
    expect(await says(first)).toMatch(/^ASK \| 2 активні коди: датчик А\. \| Спитайте/);
    expect(await says([...first, called("C0052-00", "Датчик Б"), called("C0053-00", "Датчик В")])).toMatch(/^ASK \| 4 активні коди: датчик А; датчик Б і ще 1\. \|/);
  });

  it("tells whose car the blocks are of, what overheated, the oil and the battery", async () => {
    await checked();
    const number = (numbers: CarPastSnapshot["numbers"]) => said(paper({ past: pastTold({ numbers }) }), /^Номер авто$/);
    const one = (ecuFamily: string, carNumber: "SAME" | "ANOTHER" | "UNTOLD", other: string | null = null) => ({ ecuFamily, carNumber, other });
    expect(number([one("PCM", "SAME"), one("ABS", "SAME"), one("TCM", "UNTOLD")])).toBe("FINE | VIN той самий у 2 блоках. Звірте його з кузовом і паперами.");
    expect(number([one("PCM", "SAME"), one("TCM", "ANOTHER", "SALLAAA43AA000009")])).toBe(
      "ASK | Блок «Коробка передач» називає інший VIN: SALLAAA43AA000009. | Спитайте, звідки цей блок: його могли зняти з іншого авто.",
    );
    expect(number([one("PCM", "UNTOLD")])).toBe("BLIND | Жоден блок не назвав VIN. | Звірте VIN на кузові з паперами.");
    // One that is not on this car is not blamed for its silence.
    expect(paper(past([], { numbers: [one("PCM", "SAME"), one("TCM", "UNTOLD"), one("HCM", "UNTOLD")] })).untold).toEqual(["Коробка передач"]);
    const heat = (readings: CarPastReading[]) => said(paper(past(readings)), /Перегріви/);
    expect(heat([count("HOT_COOLANT", 0, "TCM"), count("HOT_OIL", 0, "TCM"), count("HOT_GEARBOX", 0, "TCM")])).toBe("FINE | Жодного: ні двигун, ні його олива, ні коробка передач не перегрівалися.");
    expect(heat([count("HOT_COOLANT", 0, "TCM"), count("HOT_GEARBOX", 14, "TCM")])).toBe("ASK | Лічильники перегріву не порожні: коробка передач 14. | Спитайте, що ремонтували, і перевірте охолодження.");
    expect(heat([{ ecuFamily: "TCM", kind: "HOT_OIL", read: "NO_ANSWER", number: null }])).toBe("BLIND | Блок, який їх рахує, числа не дав. | Спитайте, чи перегрівався двигун.");
    expect(paper(past([count("LAMP_KILOMETRES", 9)])).counted).toContainEqual(["Проїхано з лампою двигуна", unbroken("9 км")]);
    expect(heat([])).toBe("BLIND | Це авто їх не рахує. | Спитайте, чи перегрівався двигун.");
    const oil = (readings: CarPastReading[]) => said(paper(past(readings)), /Олива/);
    expect(oil([count("OIL_KILOMETRES", 8_420), count("SERVICE_KILOMETRES", 17_580)])).toBe("FINE | Замінено 8 420 км тому, до сервісу ще 17 580 км.");
    expect(oil([count("SERVICE_KILOMETRES", 0)])).toBe("ASK | За лічильником авто, час сервісу вже настав. | Врахуйте сервіс у ціні.");
    expect(oil([])).toBe("BLIND | Коли її міняли, авто не каже. | Попросіть сервісну книжку.");
    const battery = (rows: Parameters<typeof batteryRead>[0]) => said(paper({ battery: batteryRead(rows) }), /Акумулятор/);
    const drain = (value: string) => charge("PCM", "0x4025", value, { parameter: "Battery Quiesent Current - Low Range", role: "DRAIN", unit: "mA" });
    const days = (value: string) => charge("PCM", "0x4027", value, { parameter: "Vehicle battery - Time in service", role: "HISTORY", unit: "Day" });
    expect(battery([charge("PCM", "0x4028", "81"), drain("-14.0"), days("900")])).toBe("FINE | Заряд 81 %, витік на стоянці 14 мА, вік 2 р. 5 міс.");
    expect(battery([charge("PCM", "0x4028", "58"), days("900")])).toBe("ASK | Заряд 58 %, вік 2 р. 5 міс. | Зарядіть його й перевірте під навантаженням.");
    // A counter at its end was not begun anew with the last battery: it says nothing of the age.
    expect(battery([charge("PCM", "0x4028", "81"), days("4095")])).toBe("FINE | Заряд 81 %.");
  });
});
