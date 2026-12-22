import { beforeEach, describe, expect, it } from "vitest";
import type { RoutineRunSnapshot } from "./contracts.generated";
import { outcomeOf } from "./routinesView";
import { code } from "./test/fake";
import { setLanguage } from "./words";

beforeEach(() => setLanguage("uk"));

const run = (more: Partial<RoutineRunSnapshot>): RoutineRunSnapshot => ({
  state: "COMPLETED",
  ecuFamily: "PCM",
  routine: "0x0202",
  testId: "202",
  testName: "On-demand self test",
  kind: "SELF_TEST",
  screen: true,
  operation: "ROUTINE_RUN",
  safetyClass: "SERVICE_ROUTINE",
  routeId: "hs-can",
  routeValidation: "SOURCE_BACKED",
  session: "03",
  timeMs: 5_000,
  timeoutMs: 10_000,
  startedUnixMs: 1,
  elapsedMs: 5_000,
  resultHex: null,
  verdict: null,
  unanswered: 0,
  refusal: null,
  codesBefore: [],
  codesAfter: [],
  codesFound: [],
  exchanges: [],
  error: null,
  reportAvailable: true,
  ...more,
});

describe("what a procedure came to (2026-12-22)", () => {
  it("is not known where no answer came to its start, or the cable was put to the car again under it", () => {
    const said = outcomeOf({ kind: "S" }, run({ state: "UNKNOWN" }));
    expect(said.done).toBe(false);
    expect(said.text).toMatch(/невідомо/i);
    expect(said.text).not.toMatch(/не вдалося/);
  });

  it("calls no code new where the block was not read before the test", () => {
    const said = outcomeOf({ kind: "S" }, run({ codesBefore: null, codesAfter: [code("P0171-00")], codesFound: [] }));
    expect(said.text).not.toMatch(/не записав нових кодів/);
    expect(said.text).toMatch(/які з них нові, невідомо/i);
  });

  it("does not say the block holds no code where it was not read again", () => {
    const said = outcomeOf({ kind: "S" }, run({ codesAfter: null, codesFound: [] }));
    expect(said.text).not.toMatch(/кодів: 0/);
    expect(said.text).toMatch(/невідомо/i);
  });

  it("says what the test logged where the block was read before and after it", () => {
    expect(outcomeOf({ kind: "S" }, run({ codesAfter: [code("P0171-00")], codesFound: [code("P0171-00")] })).text).toMatch(/нові коди: 1/);
    expect(outcomeOf({ kind: "S" }, run({ codesAfter: [code("P0171-00")], codesFound: [] })).text).toMatch(/не записав нових кодів; блок тримає кодів: 1/);
  });
});
