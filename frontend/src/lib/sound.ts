"use client";

/** Short synthesized feedback cues (no audio files). Callers respect the soundEffects preference. */
let ctx: AudioContext | null = null;

export function playCue(kind: "correct" | "incorrect" | "complete") {
  try {
    ctx ??= new AudioContext();
    const notes = { correct: [660, 880], incorrect: [330, 247], complete: [523, 659, 784] }[kind];
    notes.forEach((freq, i) => {
      const osc = ctx!.createOscillator();
      const gain = ctx!.createGain();
      const t = ctx!.currentTime + i * 0.09;
      osc.type = "sine";
      osc.frequency.value = freq;
      gain.gain.setValueAtTime(0.0001, t);
      gain.gain.exponentialRampToValueAtTime(0.12, t + 0.01);
      gain.gain.exponentialRampToValueAtTime(0.0001, t + 0.16);
      osc.connect(gain).connect(ctx!.destination);
      osc.start(t);
      osc.stop(t + 0.18);
    });
  } catch {
    // Audio feedback is optional; never block the lesson on it.
  }
}
