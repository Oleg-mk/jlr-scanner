import { t } from "./i18n";

/**
 * What a module's refusal means, in a person's words, with the standard's
 * number beside it for whoever looks it up. The core names a refusal by the
 * standard's own name, and that name stays in the session's file; on the screen "SecurityAccessDenied" told a tester nothing
 * (2026-12-20).
 */
const REFUSALS: Record<string, { code: string; means: string }> = {
  GeneralReject: { code: "0x10", means: "it gives no reason" },
  ServiceNotSupported: { code: "0x11", means: "it does not know such a request" },
  SubFunctionNotSupported: { code: "0x12", means: "it does not know such a request" },
  IncorrectMessageLengthOrInvalidFormat: { code: "0x13", means: "it did not take the form of the request" },
  BusyRepeatRequest: { code: "0x21", means: "it is busy, ask again in a moment" },
  ConditionsNotCorrect: { code: "0x22", means: "not in the state the car is in now" },
  RequestSequenceError: { code: "0x24", means: "something else has to be done first" },
  NoResponseFromSubnetComponent: { code: "0x25", means: "the module behind it does not answer" },
  RequestOutOfRange: { code: "0x31", means: "it keeps nothing under this address" },
  SecurityAccessDenied: { code: "0x33", means: "it asks for protected access, which ProwlOne does not open" },
  InvalidKey: { code: "0x35", means: "it asks for protected access, which ProwlOne does not open" },
  ExceededNumberOfAttempts: { code: "0x36", means: "too many attempts at protected access were made" },
  RequiredTimeDelayNotExpired: { code: "0x37", means: "it wants some time to pass first" },
  ResponsePending: { code: "0x78", means: "it was still at work on the answer" },
  SubFunctionNotSupportedInActiveSession: { code: "0x7E", means: "not in the session it is in" },
  ServiceNotSupportedInActiveSession: { code: "0x7F", means: "not in the session it is in" },
};

/** The refusal as the window says it; one the standard does not name goes by its number. */
export function refusalText(name: string | null | undefined): string {
  if (name === null || name === undefined || name === "") return "—";
  const known = REFUSALS[name];
  if (known !== undefined) return `${t(known.means)} (${known.code})`;
  const other = /^Other\((\d+)\)$/.exec(name);
  return other === null ? name : `0x${Number(other[1]).toString(16).toUpperCase().padStart(2, "0")}`;
}
