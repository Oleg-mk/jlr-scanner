import { afterEach, describe, expect, it, vi } from "vitest";
import { setCurrentLanguage } from "./i18n";
import { parameterName, stateName } from "./parameterNames";

const asked = vi.hoisted(() => vi.fn());
vi.mock("@tauri-apps/api/core", () => ({ invoke: asked }));

afterEach(() => {
  setCurrentLanguage("en");
  vi.unstubAllGlobals();
  vi.resetModules();
});

describe("what a survey offers to be read (ADR-0061)", () => {
  it("is SDD's live list where the data have one, and the catalogue's own elsewhere", async () => {
    const module = (ecuFamily: string) => ({ ecuFamily, readableIdentifiers: [{ identifier: "0xF40C", parameters: ["Engine speed"] }] });
    const wide = [{ identifier: "0x0A01", parameters: ["Rail pressure"] }];
    asked.mockImplementation((command: string) =>
      Promise.resolve(command === "survey_vehicle" ? { modules: [module("PCM"), module("ABS")] } : { modules: [{ ecuFamily: "PCM", identifiers: wide, codes: [] }] }),
    );
    vi.stubGlobal("__TAURI_INTERNALS__", {});
    vi.resetModules();
    const { createVehicleDescription, defaultLibraryClient } = await import("./library");
    const survey = await defaultLibraryClient.surveyVehicle(createVehicleDescription());
    expect(asked).toHaveBeenLastCalledWith("live_lists", { request: { context: createVehicleDescription(), ecuFamilies: ["PCM", "ABS"] } });
    expect(survey.modules.map((one) => one.readableIdentifiers[0].identifier)).toEqual(["0x0A01", "0xF40C"]);
  });

  it("is called by our Ukrainian words, which the data carry where the window has none", () => {
    setCurrentLanguage("uk");
    expect(parameterName("Rail pressure", { ukr: "Тиск у рампі", rus: "Давление в рампе" })).toBe("Тиск у рампі");
    expect(stateName("Pressed", { ukr: "натиснуто" })).toBe("натиснуто");
    // A name SDD's other language lacks is its English, and not an empty line.
    setCurrentLanguage("ru");
    expect(parameterName("Rail pressure", { rus: "" })).toBe("Rail pressure");
  });
});
