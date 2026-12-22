import { afterEach, describe, expect, it } from "vitest";
import { setCurrentLanguage } from "./i18n";
import { createModuleReadSnapshot, isFaultCodesRead } from "./moduleRead";
import { refusalText } from "./refusals";

/** Every name the core gives a refusal. */
const NAMES = [
  "GeneralReject",
  "ServiceNotSupported",
  "SubFunctionNotSupported",
  "IncorrectMessageLengthOrInvalidFormat",
  "BusyRepeatRequest",
  "ConditionsNotCorrect",
  "RequestSequenceError",
  "NoResponseFromSubnetComponent",
  "RequestOutOfRange",
  "SecurityAccessDenied",
  "InvalidKey",
  "ExceededNumberOfAttempts",
  "RequiredTimeDelayNotExpired",
  "ResponsePending",
  "SubFunctionNotSupportedInActiveSession",
  "ServiceNotSupportedInActiveSession",
];

/** "SecurityAccessDenied" stood on a tester's screen, and told him nothing (2026-12-20). */
describe("what a module's refusal means", () => {
  afterEach(() => setCurrentLanguage("en"));

  it("is said in a person's words, with the standard's number", () => {
    expect(refusalText("SecurityAccessDenied")).toBe(
      "it asks for protected access, which ProwlOne does not open (0x33)",
    );
    expect(refusalText("Other(114)")).toBe("0x72");
    expect(refusalText(null)).toBe("—");
  });

  it.each(["uk", "ru"] as const)("is said so in the window's language: %s", (language) => {
    setCurrentLanguage(language);
    for (const name of NAMES) expect(refusalText(name), name).toMatch(/^[а-яіїєґ].+ \(0x[0-9A-F]{2}\)$/i);
  });
});

describe("a refusal of the fault codes", () => {
  it("is no read of them, and opens no clear (ADR-0036, amended 2026-12-22)", () => {
    const refused = {
      ...createModuleReadSnapshot(),
      state: "SUCCEEDED" as const,
      operation: "Read fault codes",
      negativeResponse: "ConditionsNotCorrect",
    };
    expect(isFaultCodesRead(refused)).toBe(false);
    expect(isFaultCodesRead({ ...refused, negativeResponse: null })).toBe(true);
  });
});
