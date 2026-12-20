import { act, render, renderHook, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { MileagePanel } from "./components/MileagePanel";
import { LANGUAGE_STORAGE_KEY, parameterNote, setCurrentLanguage } from "./i18n";
import { createVehicleDescription } from "./library";
import {
  createMileageSnapshot,
  type MileageClient,
  type MileageReading,
} from "./mileage";
import { useMileageController } from "./useMileageController";

/**
 * The odometer read from every module (ADR-0024). The table reports what each
 * module answered and does the subtraction; it never says what a difference
 * means, a module that stayed silent is silent and not a zero, and the
 * reference is the highest running total rather than the cluster's — the
 * cluster being precisely what gets rewritten.
 */
function reading(partial: Partial<MileageReading>): MileageReading {
  return {
    ecuFamily: "ABS",
    identifier: "0xDD01",
    parameter: "Total distance",
    kind: "CURRENT",
    state: "SUCCEEDED",
    value: "268905",
    unit: "km",
    number: 268_905,
    raw: 268_905,
    difference: 0,
    routeId: "hs-can",
    routeValidation: "SOURCE_BACKED",
    rawResponseHex: "62 DD 01 00 04 1A 19",
    negativeResponse: null,
    note: null,
    reason: null,
    ...partial,
  };
}

class ScriptedClient implements MileageClient {
  steps = 0;
  starts = 0;
  finishes = 0;
  plan = 3;
  private snapshot = createMileageSnapshot();

  getState() {
    return Promise.resolve(this.snapshot);
  }

  start() {
    this.starts += 1;
    this.snapshot = { ...createMileageSnapshot(), state: "RUNNING", planned: this.plan };
    return Promise.resolve(this.snapshot);
  }

  step() {
    this.steps += 1;
    const done = this.steps >= this.plan;
    this.snapshot = {
      ...this.snapshot,
      state: done ? "FINISHED" : "RUNNING",
      asked: this.steps,
      answered: this.steps,
    };
    return Promise.resolve(this.snapshot);
  }

  finish() {
    this.finishes += 1;
    this.snapshot = { ...this.snapshot, state: "FINISHED" };
    return Promise.resolve(this.snapshot);
  }
}

describe("the mileage survey", () => {
  afterEach(() => {
    setCurrentLanguage("en");
    window.localStorage.removeItem(LANGUAGE_STORAGE_KEY);
  });

  it("walks every planned module and stops asking when the shell says it is finished", async () => {
    vi.useFakeTimers();
    try {
      const client = new ScriptedClient();
      const { result } = renderHook(() =>
        useMileageController(client, createVehicleDescription(), 10),
      );
      await act(async () => {
        await result.current.start();
      });
      expect(client.starts).toBe(1);
      await act(async () => {
        await vi.advanceTimersByTimeAsync(200);
      });
      expect(client.steps).toBe(3);
      expect(result.current.running).toBe(false);
      // Nothing more is asked once the survey is done.
      await act(async () => {
        await vi.advanceTimersByTimeAsync(500);
      });
      expect(client.steps).toBe(3);
    } finally {
      vi.useRealTimers();
    }
  });

  it("reports each module and the difference, and never says what it means", () => {
    render(
      <MileagePanel
        snapshot={{
          ...createMileageSnapshot(),
          state: "FINISHED",
          planned: 4,
          asked: 4,
          answered: 3,
          highest: 268_905,
          highestModule: "ABS",
          unit: "km",
          readings: [
            reading({}),
            reading({ ecuFamily: "IPC", identifier: "0x61BB", value: "142310", number: 142_310, difference: -126_595 }),
            reading({
              ecuFamily: "TCM",
              value: null,
              number: null,
              raw: null,
              unit: null,
              difference: null,
              state: "FAILED",
              reason: "no answer within the timeout",
            }),
            reading({
              ecuFamily: "TCM",
              identifier: "0x1EC2",
              parameter: "Gearbox stall event history  -  Odometer reading",
              kind: "EVENT",
              value: "271400",
              number: 271_400,
              difference: 2_495,
            }),
          ],
        }}
        running={false}
        adapterReady
        surveyed
      />,
    );

    // The highest running total is the reference, and it is named.
    expect(screen.getByText(/The highest reading on this car/)).toBeInTheDocument();
    expect(screen.getByText("the highest")).toBeInTheDocument();
    // The subtraction is done for the reader, sign and all.
    expect(screen.getByText("−126 595")).toBeInTheDocument();
    // An event stamped above the highest total is a positive number.
    expect(screen.getByText("+2 495")).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "Recorded at an event" })).toBeInTheDocument();
    // A module that said nothing says nothing, not zero.
    expect(screen.getByText("no answer")).toBeInTheDocument();
    expect(screen.queryByText("0 km")).not.toBeInTheDocument();
    // The honest causes are stated; no word for the dishonest one appears.
    expect(screen.getByText(/These are readings, not a conclusion/)).toBeInTheDocument();
    for (const verdict of [/rolled/i, /tamper/i, /fraud/i, /скруч/i]) {
      expect(document.body.textContent).not.toMatch(verdict);
    }
  });

  it("names the odometer the cluster keeps, and says where none is stored (ADR-0024, amended 2026-12-19)", () => {
    setCurrentLanguage("uk");
    render(
      <MileagePanel
        snapshot={{
          ...createMileageSnapshot(),
          state: "FINISHED",
          planned: 2,
          asked: 2,
          answered: 2,
          highest: 268_905,
          highestModule: "ABS",
          unit: "km",
          readings: [
            reading({}),
            reading({
              ecuFamily: "IPC",
              identifier: "0x61BB",
              parameter: "Odometer store",
              value: null,
              unit: null,
              number: null,
              raw: null,
              difference: null,
              note: "no mileage is stored in this module",
            }),
          ],
        }}
        running={false}
        adapterReady
        surveyed
      />,
    );
    // The running total every module keeps needs no name; the cluster's own does.
    expect(screen.queryByText("Total distance")).not.toBeInTheDocument();
    const cluster = screen.getByText("IPC").closest("tr");
    expect(cluster).toHaveTextContent("Odometer store");
    expect(cluster).toHaveTextContent("у цьому модулі пробіг не збережено");
  });

  it("names an event's parameter in SDD's own Russian where we have no word for it (ADR-0034, amended)", () => {
    setCurrentLanguage("ru");
    render(
      <MileagePanel
        snapshot={{
          ...createMileageSnapshot(),
          state: "FINISHED",
          planned: 1,
          asked: 1,
          answered: 1,
          highest: 268_905,
          highestModule: "ABS",
          unit: "km",
          readings: [
            reading({
              identifier: "0xDD02",
              parameter: "Odometer at last fault",
              parameterTexts: { rus: "Пробег при последней неисправности" },
              kind: "EVENT",
            }),
          ],
        }}
        running={false}
        adapterReady
        surveyed
      />,
    );
    expect(screen.getByText("Пробег при последней неисправности")).toBeVisible();
  });

  it("says what to do first, and says it in the interface's language", () => {
    setCurrentLanguage("uk");
    render(
      <MileagePanel
        snapshot={createMileageSnapshot()}
        running={false}
        adapterReady={false}
        surveyed={false}
      />,
    );
    expect(screen.getByText("Спершу підключи і перевір адаптер або стенд.")).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "Що кожен модуль каже про пробіг" })).toBeInTheDocument();
  });

  it("says in the interface's language how a reading was set against the car's own counts (ADR-0024, amended 2026-12-05)", () => {
    // The first tester's car, 2026-11-15: the ABS holds the count the other
    // modules hold and the catalogue scales it by a tenth; the parking brake
    // holds the lower part of it. The shell words the notes; the interface
    // says them in the reader's language, the figure with its comma.
    setCurrentLanguage("uk");
    render(
      <MileagePanel
        snapshot={{
          ...createMileageSnapshot(),
          state: "FINISHED",
          planned: 3,
          asked: 3,
          answered: 3,
          highest: 150_134,
          highestModule: "BCM",
          unit: "km",
          readings: [
            reading({ ecuFamily: "BCM", value: "150134", number: 150_134, raw: 150_134 }),
            reading({
              ecuFamily: "ABS",
              value: "150134",
              number: 150_134,
              raw: 150_134,
              note: "the same count as 18 other module(s); SDD's data scales it to 15013.4 km for this module; shown as the others read it",
            }),
            reading({
              ecuFamily: "PBM",
              value: "19062",
              number: 19_062,
              raw: 19_062,
              difference: null,
              note: "equal to the lower part of the count 19 other module(s) hold, as a counter that begins again after 65,535 would be; not compared",
            }),
          ],
        }}
        running={false}
        adapterReady
        surveyed
      />,
    );
    expect(
      screen.getByText(
        "те саме число, що й у 18 інших модулів; для цього модуля дані SDD масштабують його до 15013,4 km; показано так, як читають інші",
      ),
    ).toBeVisible();
    expect(
      screen.getByText(
        "дорівнює молодшій частині числа, яке зберігають 19 інших модулів, — як у лічильника, що після 65 535 починає спочатку; не порівнюється",
      ),
    ).toBeVisible();
    // The cluster's own store (an F-Type, 2026-12-20): its bytes stand the
    // other way round, or neither way gives the car's count.
    expect(
      parameterNote("its three bytes stand the other way round; read so, it is the count 26 other module(s) hold"),
    ).toBe("три байти цього запису стоять навпаки; прочитані так, вони дають те саме число, що й в інших модулях: 26");
    expect(
      parameterNote(
        "its three bytes make 9461505 km one way round and 90000 km the other; neither is the count the other modules hold; not compared",
      ),
    ).toBe(
      "три байти цього запису дають 9\u202f461\u202f505 км, якщо читати з одного боку, і 90\u202f000 км, якщо з іншого; жодне не збігається з іншими модулями, тож не порівнюється",
    );
    expect(
      parameterNote(
        "its three bytes make 14523648 km one way round and 40413 km the other; no count of other modules says which is right; not compared",
      ),
    ).toContain("інших модулів, які б показали, що правильно, немає");
    // The part that is not compared carries no difference, and no verdict.
    for (const verdict of [/rolled/i, /tamper/i, /fraud/i, /скруч/i]) {
      expect(document.body.textContent).not.toMatch(verdict);
    }
  });
});
