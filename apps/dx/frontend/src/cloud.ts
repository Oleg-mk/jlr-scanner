import { serverSaid } from "./net";
import { PROGRAM } from "./version";

/**
 * Our server (ADR-0050): the one address this window may ask, and its security policy holds it to that. The server is
 * told the person's code, the program's version and which part of the data is wanted, by its hash. Neither a car's
 * number nor anything read of a car is in a request. What comes back is only carried to the core, which judges it.
 */
export const ADDRESS = __CLOUD__;

/** Why the data did not come. */
export type Refusal = "offline" | "unknown" | "ended" | "model" | "edition" | "clock" | "disk" | "server";

export class Refused extends Error {
  constructor(
    readonly why: Refusal,
    /** The programmes the code opens, where the one wanted is not among them. */
    readonly models: string[] | null = null,
  ) {
    super(why);
  }
}

export interface Cloud {
  /** The card for a code, as the core takes it, and the programmes the code opens; null where it opens every one. */
  card(code: string): Promise<{ card: string; models: string[] | null }>;
  /** The part of the data with this SHA-256. */
  part(code: string, sha256: string): Promise<ArrayBuffer>;
}

/** A code has sixteen signs, and is read as a person types it: small letters, spaces, O for 0, I and L for 1. */
export const CODE_LENGTH = 16;
export const tidy = (typed: string): string =>
  typed
    .toUpperCase()
    .replace(/O/g, "0")
    .replace(/[IL]/g, "1")
    .replace(/[^0-9A-HJKMNP-TV-Z]/g, "");

const SAID: Record<string, Refusal> = {
  CODE_UNKNOWN: "unknown",
  CODE_ENDED: "ended",
  MODEL_NOT_OPENED: "model",
  OTHER_EDITION: "edition",
};

/** A card is a few hundred bytes; a part is up to three megabytes, and a line in a garage may be slow. */
const CARD_WITHIN = 30_000;
const PART_WITHIN = 180_000;

async function ask<T>(path: string, asked: object, within: number, take: (answer: Response) => Promise<T>): Promise<T> {
  let refused: { error?: string; models?: string[] | null } = {};
  // Not AbortSignal.timeout: Safari 16 brought it, and a Mac on macOS 12 keeps an older engine for good.
  const patience = new AbortController();
  const over = setTimeout(() => patience.abort(), within);
  try {
    const answer = await fetch(`${ADDRESS}${path}`, {
      method: "POST",
      body: JSON.stringify({ ...asked, app: PROGRAM }),
      cache: "no-store",
      credentials: "omit",
      referrerPolicy: "no-referrer",
      redirect: "error",
      signal: patience.signal,
    });
    serverSaid(true);
    if (answer.ok) return await take(answer);
    refused = await answer.json().catch(() => ({}));
  } catch {
    serverSaid(false);
    throw new Refused("offline");
  } finally {
    clearTimeout(over);
  }
  throw new Refused(SAID[refused.error ?? ""] ?? "server", refused.models ?? null);
}

export const cloud: Cloud = {
  card: (code) =>
    // A program that says nothing of its cards' layout is one of before 2026-12-31, and is given the card it knows.
    ask("/v1/card", { code, schema: 3 }, CARD_WITHIN, async (answer) => {
      const { card, models } = (await answer.json()) as { card: object; models: string[] | null };
      return { card: JSON.stringify(card), models };
    }),
  part: (code, sha256) => ask("/v1/part", { code, sha256 }, PART_WITHIN, (answer) => answer.arrayBuffer()),
};
