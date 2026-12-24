import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
const url = `/api/v1/audio/${"a".repeat(64)}.mp3`;
describe("ready course recordings", () => {
  beforeEach(() => {
    vi.resetModules();
  });
  afterEach(() => {
    vi.unstubAllGlobals();
  });
  it("resolves each voice once and fetches immutable cached MP3s without a browser model", async () => {
    const fetcher = vi.fn(async (path: string) =>
      path.endsWith("resolve") ? new Response(JSON.stringify({ url })) : new Response(new Blob(["mp3"], { type: "audio/mpeg" })),
    );
    const worker = vi.fn();
    vi.stubGlobal("fetch", fetcher);
    vi.stubGlobal("Worker", worker);
    const { synthesize, voiceFor } = await import("./kokoro");
    expect([voiceFor("us", "primary"), voiceFor("us", "secondary"), voiceFor("uk", "primary"), voiceFor("uk", "secondary")]).toEqual([
      "af_heart",
      "am_michael",
      "bf_emma",
      "bm_george",
    ]);
    const signal = new AbortController().signal;
    expect((await synthesize(" Hello. ", "us", "primary", false, signal, vi.fn())).size).toBeGreaterThan(0);
    await synthesize("Hello.", "us", "primary", true, signal, vi.fn());
    expect(fetcher.mock.calls.filter(([p]) => p.endsWith("resolve"))).toHaveLength(1);
    expect(fetcher).toHaveBeenCalledWith(url, { signal, cache: "force-cache" });
    expect(worker).not.toHaveBeenCalled();
  });
  it("rejects untrusted URLs and aborts before starting any request", async () => {
    const fetcher = vi.fn().mockResolvedValue(new Response(JSON.stringify({ url: "https://other.example/audio.mp3" })));
    vi.stubGlobal("fetch", fetcher);
    const { synthesize } = await import("./kokoro");
    const c = new AbortController();
    c.abort();
    await expect(synthesize("Hello.", "us", "primary", false, c.signal, vi.fn())).rejects.toMatchObject({ name: "AbortError" });
    expect(fetcher).not.toHaveBeenCalled();
    await expect(synthesize("Hello.", "us", "primary", false, new AbortController().signal, vi.fn())).rejects.toThrow("invalid_audio_response");
  });
});
