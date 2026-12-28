import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { DtcHelp } from "./components/DtcHelp";
import type { DtcHelpClient, DtcHelpSnapshot } from "./dtcHelp";
import { resetHelpLanguage } from "./helpLanguage";
import { LanguageContext, setCurrentLanguage } from "./i18n";
import { createVehicleDescription } from "./library";
import type { DtcSummary } from "./moduleRead";

/**
 * The help under a code is SDD's own text in English or Russian (ADR-0034):
 * a Ukrainian interface reads Russian by default, can switch to English, and
 * is offered nothing else. A library issued without the Russian pack shows
 * English and says so.
 */
function code(helpTexts: Record<string, string[]>): DtcSummary {
  return {
    code: "P0300",
    codeBytes: [0x03, 0x00],
    failureType: "00",
    status: "0x2F",
    description: "Random / multiple cylinder misfire detected",
    descriptionScope: null,
    failureTypeText: null,
    failureTypeTexts: {},
    descriptionDataTexts: {},
    descriptionTexts: {},
    help: ["Possible causes:", "Ignition, fuel or compression"],
    helpTexts,
    helpNote: null,
    helpPending: false,
  } as unknown as DtcSummary;
}

const CAR = { ...createVehicleDescription(), vehicleProgram: "PROGRAM-A", modelYear: 2010 };

function show(dtc: DtcSummary, language: "uk" | "en" | "ru", client?: DtcHelpClient) {
  setCurrentLanguage(language);
  return render(
    <LanguageContext.Provider value={language}>
      <DtcHelp dtc={dtc} ecuFamily="PCM" vehicle={CAR} client={client} />
    </LanguageContext.Provider>,
  );
}

describe("the help under a code, in SDD's own languages", () => {
  beforeEach(() => resetHelpLanguage());
  afterEach(() => {
    cleanup();
    setCurrentLanguage("en");
  });

  it("reads Russian to a Ukrainian interface and offers only English beside it", () => {
    show(code({ rus: ["Возможные причины:", "Зажигание, топливо или компрессия"] }), "uk");
    expect(screen.getByText("Зажигание, топливо или компрессия")).toBeInTheDocument();
    expect(screen.queryByText("Ignition, fuel or compression")).not.toBeInTheDocument();
    // Two choices and no third: SDD has no Ukrainian and we write none.
    const buttons = screen.getAllByRole("button");
    expect(buttons.map((button) => button.textContent)).toEqual(["Англійська", "Російська"]);
    expect(screen.getByRole("button", { name: "Російська" })).toHaveAttribute(
      "aria-pressed",
      "true",
    );
  });

  it("switches to English on request and remembers it", () => {
    show(code({ rus: ["Возможные причины:", "Зажигание, топливо или компрессия"] }), "uk");
    fireEvent.click(screen.getByRole("button", { name: "Англійська" }));
    expect(screen.getByText("Ignition, fuel or compression")).toBeInTheDocument();
    expect(screen.queryByText("Зажигание, топливо или компрессия")).not.toBeInTheDocument();
    cleanup();
    // A fresh render keeps the choice.
    show(code({ rus: ["Возможные причины:", "Зажигание, топливо или компрессия"] }), "uk");
    expect(screen.getByText("Ignition, fuel or compression")).toBeInTheDocument();
  });

  it("reads English to an English interface by default", () => {
    show(code({ rus: ["Возможные причины:", "Зажигание, топливо или компрессия"] }), "en");
    expect(screen.getByText("Ignition, fuel or compression")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "English" })).toHaveAttribute(
      "aria-pressed",
      "true",
    );
  });

  it("shows English and says so when the library has no Russian for the screen", () => {
    show(code({}), "uk");
    expect(screen.getByText("Ignition, fuel or compression")).toBeInTheDocument();
    expect(
      screen.getByText("У цій бібліотеці немає російського тексту для цього."),
    ).toBeInTheDocument();
  });
});

/**
 * A library file's help is most of the file, and a check does not stop to
 * read it (ADR-0048, amended 2026-12-16): the code says that its help is
 * unread, and opening the code is what reads it.
 */
describe("the help a check left unread", () => {
  beforeEach(() => resetHelpLanguage());
  afterEach(() => {
    cleanup();
    setCurrentLanguage("en");
  });

  const unread = { ...code({}), help: [], failureType: "87", helpPending: true } as DtcSummary;

  /** A library that answers when the test says so. */
  function library() {
    let answer: (help: DtcHelpSnapshot) => void = () => undefined;
    let refuse: (reason: Error) => void = () => undefined;
    const load = vi.fn(
      () =>
        new Promise<DtcHelpSnapshot>((resolve, reject) => {
          answer = resolve;
          refuse = reject;
        }),
    );
    return {
      client: { load } satisfies DtcHelpClient,
      load,
      answer: (help: DtcHelpSnapshot) => act(async () => answer(help)),
      refuse: () => act(async () => refuse(new Error("no file"))),
    };
  }

  /** What a click on the fold's title does; jsdom sends no `toggle` of its own in every version. */
  function open(container: HTMLElement) {
    const fold = container.querySelector("details");
    if (fold === null) throw new Error("no fold");
    fold.open = true;
    fireEvent(fold, new Event("toggle"));
  }

  it("asks for nothing until the code is opened, and then for this code on this car", async () => {
    const { client, load, answer } = library();
    const { container } = show(unread, "en", client);
    expect(screen.getByText("What the data says about this code")).toBeInTheDocument();
    expect(load).not.toHaveBeenCalled();

    open(container);
    expect(load).toHaveBeenCalledWith({
      code: "P0300",
      failureType: "87",
      ecuFamily: "PCM",
      context: CAR,
    });
    expect(screen.getByRole("status")).toHaveTextContent("Reading it from the library…");

    await answer({ help: ["Check the connector."], helpTexts: {}, helpNote: null });
    expect(screen.getByText("Check the connector.")).toBeInTheDocument();
    expect(screen.queryByRole("status")).not.toBeInTheDocument();
  });

  it("says that the library holds nothing, or that it needs the model year", async () => {
    const nothing = library();
    const first = show(unread, "uk", nothing.client);
    open(first.container);
    await nothing.answer({ help: [], helpTexts: {}, helpNote: null });
    expect(screen.getByText("У бібліотеці про цей код нічого немає.")).toBeInTheDocument();
    cleanup();

    const several = library();
    const second = show(unread, "en", several.client);
    open(second.container);
    const note = "describe the vehicle's model year and engine to choose between them";
    await several.answer({ help: [], helpTexts: {}, helpNote: note });
    expect(screen.getByText(note)).toBeInTheDocument();
  });

  it("says that the reading failed, and does not call it an empty library", async () => {
    const { client, refuse } = library();
    const { container } = show(unread, "en", client);
    open(container);
    await refuse();
    expect(screen.getByRole("alert")).toHaveTextContent("It could not be read from the library.");
  });
});
