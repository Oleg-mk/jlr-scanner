import { afterEach, describe, expect, it, vi } from "vitest";
import { ADDRESS, cloud, Refused, tidy } from "./cloud";
import { internet } from "./net";

const answer = (body: BodyInit, status = 200) => vi.fn().mockImplementation(async () => new Response(body, { status }));
const asked = (fetched: ReturnType<typeof answer>) => {
  const [address, request] = fetched.mock.calls[0] as [string, RequestInit];
  return { address, body: JSON.parse(String(request.body)) as Record<string, unknown>, method: request.method };
};

afterEach(() => vi.unstubAllGlobals());

describe("our server", () => {
  it("is asked for a card with the code and the program's version, and nothing else", async () => {
    const fetched = answer(JSON.stringify({ card: { issued_to: "T" }, models: ["L319"] }));
    vi.stubGlobal("fetch", fetched);
    expect(await cloud.card("K7QF9M2TXR4D80HV")).toEqual({ card: '{"issued_to":"T"}', models: ["L319"] });
    const { address, body, method } = asked(fetched);
    expect([address, method]).toEqual([`${ADDRESS}/v1/card`, "POST"]);
    // The card says which edition it opens to a program that asks for one of that layout (2026-12-31).
    expect(Object.keys(body)).toEqual(["code", "schema", "app"]);
    expect(body.schema).toBe(3);
    expect(body.app).toMatch(/^ProwlOne DX \d+\.\d+\.\d+$/);
  });

  it("gives a part by its hash, and says in one word why it did not", async () => {
    vi.stubGlobal("fetch", answer(new Uint8Array([1, 2, 3])));
    expect(new Uint8Array(await cloud.part("CODE", "ab"))).toEqual(new Uint8Array([1, 2, 3]));
    const why = async (fetched: unknown) => {
      vi.stubGlobal("fetch", fetched);
      const refused = await cloud.part("CODE", "ab").catch((error: unknown) => error);
      expect(refused).toBeInstanceOf(Refused);
      return refused as Refused;
    };
    expect(await why(answer('{"error":"MODEL_NOT_OPENED","models":["L319"]}', 403))).toMatchObject({ why: "model", models: ["L319"] });
    expect((await why(answer('{"error":"CODE_ENDED"}', 403))).why).toBe("ended");
    expect((await why(answer("<html>", 502))).why).toBe("server");
    // Whatever it answered, it was there; the sign beside the voltage is told of both.
    expect(internet()).toBe("on");
    expect((await why(vi.fn().mockRejectedValue(new TypeError("no line")))).why).toBe("offline");
    expect(internet()).toBe("silent");
    window.dispatchEvent(new Event("online"));
    expect(internet()).toBe("on");
  });

  it("is asked by an older Mac too, and given up in its time", async () => {
    // The engine of a Mac on macOS 12 has no AbortSignal.timeout (Safari 16 brought it): on 2026-12-27 the window there
    // said that the server does not answer and had sent it nothing.
    vi.stubGlobal("AbortSignal", class extends AbortSignal {});
    Object.defineProperty(AbortSignal, "timeout", { value: undefined, configurable: true });
    const fetched = answer(JSON.stringify({ card: { issued_to: "T" }, models: null }));
    vi.stubGlobal("fetch", fetched);
    expect(await cloud.card("K7QF9M2TXR4D80HV")).toEqual({ card: '{"issued_to":"T"}', models: null });
    expect(fetched).toHaveBeenCalledTimes(1);

    vi.useFakeTimers();
    try {
      vi.stubGlobal(
        "fetch",
        vi.fn().mockImplementation(
          (_: string, request: RequestInit) =>
            new Promise((_answered, failed) => request.signal?.addEventListener("abort", () => failed(new Error("given up")))),
        ),
      );
      const refused = cloud.card("K7QF9M2TXR4D80HV").catch((error: unknown) => error);
      await vi.advanceTimersByTimeAsync(29_000);
      expect(await Promise.race([refused, Promise.resolve("waits")])).toBe("waits");
      await vi.advanceTimersByTimeAsync(2_000);
      expect(await refused).toMatchObject({ why: "offline" });
      expect(vi.getTimerCount()).toBe(0);
    } finally {
      vi.useRealTimers();
    }
  });

  it("reads a code as a person types it", () => {
    expect(tidy(" k7qf 9m2t-xr4d-8ohv\n")).toBe("K7QF9M2TXR4D80HV");
    expect(tidy("il01")).toBe("1101");
  });
});
