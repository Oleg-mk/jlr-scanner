import { describe, expect, it } from "vitest";
import { dtcStatusWords } from "./moduleRead";

// The status byte as the tester's car gave it on 2026-12-01: 0x28 and 0x68
// are confirmed codes, 0x2F a fault present now with the lamp requested
// (its Autel called it Permanent); a historic code has neither bit.
describe("dtcStatusWords", () => {
  it("names a confirmed code", () => {
    expect(dtcStatusWords("28")).toEqual({ word: "Confirmed", lamp: false });
    expect(dtcStatusWords("68")).toEqual({ word: "Confirmed", lamp: false });
  });
  it("names a fault present now, with the lamp", () => {
    expect(dtcStatusWords("2F")).toEqual({ word: "Present now", lamp: false });
    expect(dtcStatusWords("AF")).toEqual({ word: "Present now", lamp: true });
  });
  it("names a pending and a historic code", () => {
    expect(dtcStatusWords("04")).toEqual({ word: "Pending", lamp: false });
    expect(dtcStatusWords("20")).toEqual({ word: "Historic", lamp: false });
    expect(dtcStatusWords("00")).toEqual({ word: "Historic", lamp: false });
  });
  it("does not guess at a byte it cannot read", () => {
    expect(dtcStatusWords("zz")).toEqual({ word: "Status unknown", lamp: false });
  });
});
