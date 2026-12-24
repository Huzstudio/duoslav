import type { EnglishVariant } from "@/lib/api/types";
import type { TtsProgress, Voice } from "./protocol";

export type Speaker = "primary" | "secondary";
export const voiceFor = (variant: EnglishVariant, speaker: Speaker): Voice =>
  variant === "uk" ? (speaker === "secondary" ? "bm_george" : "bf_emma") : speaker === "secondary" ? "am_michael" : "af_heart";
let ready = false;
export const isKokoroReady = () => ready;
const urls = new Map<string, string>();
/** Compatibility name: retrieves an offline-generated course recording; no browser inference. */
export async function synthesize(
  text: string,
  variant: EnglishVariant,
  speaker: Speaker,
  _slow: boolean,
  signal: AbortSignal,
  progress: (value: TtsProgress) => void,
): Promise<Blob> {
  if (signal.aborted) throw new DOMException("Aborted", "AbortError");
  const normalized = text.trim().replace(/\s+/g, " ");
  if (!normalized || normalized.length > 16000) throw new Error("tts_invalid_text");
  const voice = voiceFor(variant, speaker);
  const key = JSON.stringify([normalized, voice]);
  progress({ phase: "loading" });
  let url = urls.get(key);
  if (!url) {
    const response = await fetch("/api/v1/audio/resolve", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ text: normalized, voice }),
      signal,
    });
    if (!response.ok) throw new Error("course_audio_unavailable");
    const data: unknown = await response.json();
    if (!data || typeof data !== "object" || !("url" in data) || typeof data.url !== "string" || !/^\/api\/v1\/audio\/[a-f0-9]{64}\.mp3$/.test(data.url))
      throw new Error("invalid_audio_response");
    url = data.url;
    urls.set(key, url);
    while (urls.size > 512) urls.delete(urls.keys().next().value!);
  }
  const response = await fetch(url, { signal, cache: "force-cache" });
  if (!response.ok) throw new Error("course_audio_unavailable");
  const blob = await response.blob();
  if (!blob.size || blob.size > 16 * 1024 * 1024) throw new Error("invalid_audio_response");
  ready = true;
  return blob;
}

let activeStop: (() => void) | undefined;
/** Shared across lesson, vocabulary and dialogue controls. */
export function claimAudio(stop: () => void): () => void {
  activeStop?.();
  activeStop = stop;
  return () => {
    if (activeStop === stop) activeStop = undefined;
  };
}
