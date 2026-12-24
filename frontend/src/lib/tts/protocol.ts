export type Voice = "af_heart" | "am_michael" | "bf_emma" | "bm_george";
export type TtsProgress = { phase: "loading" | "generating"; percent?: number };
export type TtsRequest = { id: number; text: string; voice: Voice; speed: number };
export type WorkerRequest = TtsRequest | { cancel: number };
export type WorkerReply = { id: number; progress: TtsProgress } | { id: number; blob: Blob } | { id: number; error: true };

/** Keep phoneme sequences well below Kokoro's token limit, including long reading passages. */
export function chunks(text: string): string[] {
  const out: string[] = [];
  for (const sentence of text.trim().split(/(?<=[.!?])\s+|\n+/)) {
    let part = "";
    for (const word of sentence.split(/\s+/)) {
      if (part && part.length + 1 + word.length > 220) {
        out.push(part);
        part = "";
      }
      part += (part ? " " : "") + word;
    }
    if (part) out.push(part);
  }
  return out;
}

/** Mono 24 kHz PCM WAV; include each generated segment, never concatenate WAV headers. */
export function wav(parts: Float32Array[], sampleRate = 24000): Blob {
  const length = parts.reduce((sum, p) => sum + p.length, 0);
  const bytes = new ArrayBuffer(44 + length * 2);
  const view = new DataView(bytes);
  const label = (at: number, value: string) => [...value].forEach((c, i) => view.setUint8(at + i, c.charCodeAt(0)));
  label(0, "RIFF");
  view.setUint32(4, 36 + length * 2, true);
  label(8, "WAVEfmt ");
  view.setUint32(16, 16, true);
  view.setUint16(20, 1, true);
  view.setUint16(22, 1, true);
  view.setUint32(24, sampleRate, true);
  view.setUint32(28, sampleRate * 2, true);
  view.setUint16(32, 2, true);
  view.setUint16(34, 16, true);
  label(36, "data");
  view.setUint32(40, length * 2, true);
  let offset = 44;
  for (const part of parts) {
    for (const value of part) {
      const sample = Math.max(-1, Math.min(1, value));
      view.setInt16(offset, Math.round(sample * (sample < 0 ? 32768 : 32767)), true);
      offset += 2;
    }
  }
  return new Blob([bytes], { type: "audio/wav" });
}
