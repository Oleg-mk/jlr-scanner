import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { App } from "./App";
import type { ServiceProcedureList, ServiceProcedureSummary, VehicleContextInput } from "./contracts.generated";
import { CarSession, type Pace } from "./session";
import { DISCOVERY, fake, line, named, step, VIN, whole, type Fake } from "./test/fake";
import { setLanguage } from "./words";

const QUICK: Pace = { watch: 5, follow: 1, askAgain: 5, askFor: 20, volts: 5, restart: 1 };
const key = (name: string | RegExp) => screen.getByRole("button", { name });
const tile = (label: string) => screen.getByText(label, { selector: ".stat .eyebrow" }).closest(".stat") as HTMLElement;
const rows = () => within(screen.getByRole("table")).getAllByRole("row");
const texts = () => rows().map((row) => row.textContent);
const row = (words: RegExp) => rows().find((one) => words.test(one.textContent ?? "")) as HTMLElement;
const details = (words: RegExp) => fireEvent.click(within(row(words)).getByRole("button", { name: "Деталі" }));
const panel = () => document.querySelector(".rtpanel") as HTMLElement;
const atHead = () => [...document.querySelectorAll(".headbtns button")].map((one) => one.textContent);
/** The steps as they stand: the number, who, and what, those of a choice after it. */
const steps = () =>
  [...panel().querySelectorAll(".prsteps > li")].map((one) =>
    [":scope > .prno", ":scope > .who", ":scope > .prsay"].map((part) => one.querySelector(part)?.textContent ?? "").join(" | "),
  );

/** Opens the page «Тести та сервіс» of a car that has been checked. */
async function page(car: Fake, engine?: RegExp): Promise<void> {
  render(<App session={new CarSession(car.core, QUICK)} />);
  // A car that does not name its engine is asked about before anything is read.
  if (engine !== undefined) fireEvent.click(await screen.findByRole("button", { name: engine }));
  await screen.findByText(/прочитано \d+/);
  fireEvent.click(key("Тести та сервіс"));
}

/** And its second list. */
async function second(procedures: ServiceProcedureSummary[], more: Partial<ServiceProcedureList> = {}): Promise<void> {
  await page(fake({ cable: "ADAPTER_DETECTED", procedures: () => ({ procedures, waitingForEngine: 0, byConfiguration: false, ...more }) }));
  fireEvent.click(key("Калібрування та сервіс"));
  await waitFor(() => expect(screen.queryByText("Складаю перелік процедур…")).toBeNull());
}

// Made up here, as every name and number of them.
const PADS = whole("pads", line("Заміна колодок", "Pad change", "Замена колодок"), {
  length: 7,
  why: [line("Розводить супорти.", "Opens the calipers.", "Разводит суппорты.")],
  steps: [
    step("YOU", "IGNITION_ON"),
    step("PROGRAM", "VOLTAGE", { volts: "12.5" }),
    step("BLOCK", "ROUTINE", {
      ecuFamily: "ABS",
      seconds: 40,
      protected: true,
      routine: "0x0406",
      text: [line("Розводить супорти.", "Opens the calipers.", "Разводит суппорты.")],
    }),
    step("YOU", "CHOICE", {
      text: [line("Педаль тверда?", "Is the pedal firm?", "Педаль твёрдая?")],
      options: [
        { label: null, answer: "YES", steps: [] },
        {
          label: null,
          answer: "NO",
          steps: [
            step("YOU", "TEXT", { text: [line("Натисніть педаль п’ять разів.", "Press the pedal five times.", "Нажмите педаль пять раз.")] }),
            step("PROGRAM", "WAIT", { seconds: 150 }),
          ],
        },
      ],
    }),
    step("YOU", "IGNITION_OFF"),
  ],
  fails: [line("Перевірте запобіжники.", "Check the fuses.", "Проверьте предохранители.")],
});
const LAST = whole("last", line("Прибирання", "Tidying", "Уборка"), { group: line("Інше", "Other", "Прочее"), ecuFamilies: ["BCM"] });
const SENSOR = line("Калібрування датчика", "Sensor calibration", "Калибровка датчика");
const INTERVAL = whole("interval", line("Новий інтервал", "Service interval reset", "Новый интервал"), {
  group: line("Двигун", "Engine", "Двигатель"),
  ecuFamilies: ["PCM"],
  steps: [step("BLOCK", "ROUTINE", { ecuFamily: "PCM", protected: true, routine: "0x4064" })],
});
const BATTERY = whole("battery", line("Заміна акумулятора", "Battery replacement", "Замена аккумулятора"), {
  group: line("Акумулятор", "Battery", "Аккумулятор"),
  ecuFamilies: ["BCM"],
});

beforeEach(() => {
  window.localStorage.clear();
  act(() => setLanguage("uk"));
});

describe("the service procedures, whole (ADR-0051)", () => {
  it("are counted as the language counts them (2027-01-02)", async () => {
    await second([1, 2, 3, 4, 5].map((n) => ({ ...LAST, id: `last-${n}` })));
    expect(tile("Калібрування та сервіс")).toHaveTextContent(/5\s*процедур цього авто, крок за кроком/);
  });

  it("stand by the car's systems, and each is told from its first step to its last", async () => {
    await second([LAST, PADS]);
    expect(tile("Калібрування та сервіс")).toHaveTextContent(/2.*процедури цього авто, крок за кроком/);
    // SDD's own order of the systems, and what belongs under none of them last.
    expect(texts()).toEqual([
      "БлокПроцедураКроківДеталі",
      "Гальма · 1",
      expect.stringMatching(/^ABS.*Заміна колодокпотрібен захищений доступ7Деталі$/),
      "Інше · 1",
      expect.stringMatching(/^BCM.*Прибирання1Деталі$/),
    ]);
    expect(within(panel()).getByText("Оберіть процедуру в переліку: «Деталі».")).toBeVisible();
    details(/Заміна колодок/);
    expect(within(panel()).getByRole("heading", { name: "Заміна колодок" })).toBeVisible();
    // The last step has the number the list gives.
    expect(steps()).toEqual([
      "1 | Ви | Увімкніть запалювання, двигун не заводьте.",
      "2 | Програма | Перевіряє акумулятор: потрібно щонайменше 12,5 В.",
      "3 | Блок ABS · до 40 с | Розводить супорти.",
      "4 | Ви | Педаль тверда?",
      "5 | Ви | Натисніть педаль п’ять разів.",
      "6 | Програма · 2,5 хв | Чекає.",
      "7 | Ви | Вимкніть запалювання.",
    ]);
    const options = [...panel().querySelectorAll(".propt")].map((one) => one.textContent);
    expect(options[0]).toBe("Якщо такОдразу до наступного кроку.");
    expect(options[1]).toMatch(/^Якщо ні5/);
    expect(within(panel()).getByText("Перевірте запобіжники.")).toBeVisible();
    // It is shown, and nothing of it is run; what the product does not open is said.
    expect(within(panel()).getByText("Поки лише показуємо, запуск — у планах.")).toBeVisible();
    expect(within(panel()).getByText("Крок 3 потребує захищеного доступу, а його ProwlOne DX не відкриває.")).toBeVisible();
    expect(within(panel()).queryByRole("button", { name: "Запустити" })).toBeNull();
    // No Ukrainian is left in English.
    fireEvent.click(key("Мова: Українська"));
    fireEvent.click(key("English"));
    expect(within(panel()).getByText("Press the pedal five times.")).toBeVisible();
    expect((document.body.textContent ?? "").match(/[а-яіїєґ]+/gi) ?? []).toEqual([]);
  });

  it("of one name and one block are told apart, and why there are several is said", async () => {
    await second([whole("a", SENSOR), whole("b", SENSOR)], { byConfiguration: true });
    expect(texts().slice(2)).toEqual([
      expect.stringContaining("Калібрування датчика · варіант 1"),
      expect.stringContaining("Калібрування датчика · варіант 2"),
    ]);
    details(/варіант 2/);
    expect(within(panel()).getByText(/є кілька варіантів цієї процедури/)).toBeVisible();
    expect(screen.getAllByText(/на авто може не бути: його конфігурацію не прочитано/)[0]).toBeInTheDocument();
  });

  it("that the engine decides are asked for once more when another is chosen", async () => {
    const identity = named(VIN, { ...DISCOVERY, powertrain: null });
    const car = fake({
      cable: "ADAPTER_DETECTED",
      identity: () => ({ ...identity, decoded: { ...identity.decoded!, attributes: [], suggestedPowertrain: null } }),
      procedures: ({ powertrain }: VehicleContextInput) => ({
        procedures: powertrain === "V8NA" ? [PADS] : [PADS, INTERVAL],
        waitingForEngine: powertrain === "V8NA" ? 1 : 0,
        byConfiguration: false,
      }),
    });
    await page(car, /^5,0 л · V8/);
    fireEvent.click(key("Калібрування та сервіс"));
    expect((await screen.findAllByText(/Процедур саме для цього двигуна в даних немає/))[0]).toBeInTheDocument();
    fireEvent.click(key("Огляд"));
    fireEvent.click(key(/^Двигун 5,0 л/));
    fireEvent.click(key(/^3,0 л · V6 · дизель/));
    await screen.findByText(/прочитано \d+/);
    fireEvent.click(key("Тести та сервіс"));
    await waitFor(() => expect(texts()).toContainEqual(expect.stringMatching(/^PCM.*Новий інтервал/)));
    expect(car.asked.filter((what) => what.startsWith("procedures"))).toEqual(["procedures L319 MY10 V8NA", "procedures L319 MY10 V6DIESEL"]);
    expect(screen.queryByText(/саме для цього двигуна/)).toBeNull();
  });

  it("open from a reset that is not run, and stand in the place of one the car's blocks do not have", async () => {
    await page(fake({ cable: "ADAPTER_DETECTED", procedures: () => ({ procedures: [PADS, INTERVAL, BATTERY], waitingForEngine: 0, byConfiguration: false }) }));
    await waitFor(() => expect(tile("Калібрування та сервіс")).toHaveTextContent("3"));
    details(/Сервісний інтервал/);
    fireEvent.click(within(panel()).getByRole("button", { name: "Показати всі кроки" }));
    expect(key("Калібрування та сервіс")).toHaveAttribute("aria-pressed", "true");
    expect(within(panel()).getByRole("heading", { name: "Новий інтервал" })).toBeVisible();
    // The other list of the same page is a jump too (2026-12-27): it is led back from as another page is, to the same reset.
    expect(atHead()).toEqual(["← Повернутися до самотестів і скидань", "Конфігурація →"]);
    fireEvent.click(key("← Повернутися до самотестів і скидань"));
    expect(key("Самотести й скидання")).toHaveAttribute("aria-pressed", "true");
    expect(atHead()).toEqual(["← Поточні дані", "Конфігурація →"]);
    // And once a person has gone back by the list's own key, there is nothing to lead back to.
    fireEvent.click(within(panel()).getByRole("button", { name: "Показати всі кроки" }));
    // No block of this car resets anything after a battery: SDD's own procedure is where it is looked for.
    fireEvent.click(key("Самотести й скидання"));
    expect(atHead()).toEqual(["← Поточні дані", "Конфігурація →"]);
    expect(row(/Після заміни акумулятора/)).toHaveTextContent(/^BCM.*Заміна акумуляторалише показуємо/);
    details(/Після заміни акумулятора/);
    expect(within(panel()).getByRole("heading", { name: "Заміна акумулятора" })).toBeVisible();
  });

  it("stand in the columns the self tests stand in, so that the switch between the two moves none (2026-12-27)", async () => {
    await page(fake({ cable: "ADAPTER_DETECTED", procedures: () => ({ procedures: [PADS, INTERVAL], waitingForEngine: 0, byConfiguration: false }) }));
    const columns = () => [...screen.getByRole("table").querySelectorAll("thead th")].map((one) => one.className);
    const place = () => (screen.getByRole("table").closest(".split") as HTMLElement).className;
    expect(columns()).toEqual(["by", "", "num", "det"]);
    const before = place();
    expect(before).toContain("prsplit");
    fireEvent.click(key("Калібрування та сервіс"));
    await waitFor(() => expect(texts()).toContainEqual(expect.stringMatching(/Заміна колодок/)));
    expect(columns()).toEqual(["by", "", "num", "det"]);
    // Where the window is a laptop's, the lists of self tests keep their three quarters: said by a class, and by nothing else.
    expect(before.replace(" runs", "")).toBe(place());
  });

  it("say their steps under the name in a laptop's window, where a column of them would leave the name none (2026-12-27)", async () => {
    vi.stubGlobal("matchMedia", (media: string) => ({ media, matches: media.includes("max-width:1599px"), addEventListener: () => undefined, removeEventListener: () => undefined }));
    try {
      await second([LAST, PADS]);
      expect([...screen.getByRole("table").querySelectorAll("thead th")].map((one) => one.className)).toEqual(["by", "", "det"]);
      expect(row(/Заміна колодок/)).toHaveTextContent(/Заміна колодок7 кроків · потрібен захищений доступДеталі$/);
      expect(row(/Прибирання/)).toHaveTextContent(/Прибирання1 крокДеталі$/);
      // A system's name goes across the whole row there too.
      expect(row(/^Гальма/).querySelector("th")).toHaveAttribute("colspan", "3");
    } finally {
      vi.unstubAllGlobals();
    }
  });

  it("are said to be none where the data has none, and are asked for again where they could not be read", async () => {
    let read = false;
    const car = fake({
      cable: "ADAPTER_DETECTED",
      procedures: () => (read ? { procedures: [], waitingForEngine: 0, byConfiguration: false } : null),
    });
    await page(car);
    fireEvent.click(key("Калібрування та сервіс"));
    expect(await screen.findByText(/Перелік процедур не вдалося прочитати/)).toBeVisible();
    expect(tile("Калібрування та сервіс")).toHaveTextContent("—");
    read = true;
    fireEvent.click(key("Огляд"));
    fireEvent.click(key("Тести та сервіс"));
    expect(await screen.findByText("Для цього авто таких процедур у даних немає.")).toBeVisible();
    expect(tile("Калібрування та сервіс")).toHaveTextContent(/0.*для цього авто немає/);
  });
});
