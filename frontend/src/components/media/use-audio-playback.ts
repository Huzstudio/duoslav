"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import type { AudioSource, EnglishVariant } from "@/lib/api/types";
import { claimAudio, synthesize, type Speaker } from "@/lib/tts/kokoro";
import type { TtsProgress } from "@/lib/tts/protocol";

export function useAudioPlayback(audio: AudioSource, variant: EnglishVariant, speaker: Speaker = "primary") {
  const el = useRef<HTMLAudioElement | null>(null);
  const request = useRef<AbortController | null>(null);
  const release = useRef<(() => void) | null>(null);
  const url = useRef<string | null>(null);
  const [mode, setMode] = useState<"normal" | "slow" | null>(null);
  const [progress, setProgress] = useState<TtsProgress | null>(null);
  const [failed, setFailed] = useState(false);
  const { speechText } = audio;
  const src = audio.variants?.[variant]?.src ?? audio.src;
  const slowSrc = audio.variants?.[variant]?.slowSrc ?? audio.slowSrc;
  const synthesized = !src && Boolean(speechText?.trim());
  const available = Boolean(src) || synthesized;

  const stop = useCallback(() => {
    request.current?.abort();
    request.current = null;
    if (el.current) {
      el.current.onended = null;
      el.current.onerror = null;
      el.current.pause();
      el.current.removeAttribute("src");
      el.current.load();
      el.current = null;
    }
    if (url.current) URL.revokeObjectURL(url.current);
    url.current = null;
    release.current?.();
    release.current = null;
    setMode(null);
    setProgress(null);
  }, []);

  const play = useCallback(
    async (next: "normal" | "slow") => {
      stop();
      if (!available) return;
      release.current = claimAudio(stop);
      const controller = new AbortController();
      request.current = controller;
      setFailed(false);
      setMode(next);
      // Create the media element within the listening gesture.
      const player = new Audio();
      el.current = player;
      try {
        let source = next === "slow" && slowSrc ? slowSrc : src;
        if (!source && speechText) {
          setProgress({ phase: "loading" });
          const blob = await synthesize(speechText, variant, speaker, next === "slow", controller.signal, setProgress);
          if (controller.signal.aborted) return;
          source = URL.createObjectURL(blob);
          url.current = source;
        }
        if (controller.signal.aborted || !source) return;
        player.src = source;
        player.playbackRate = next === "slow" && !slowSrc ? 0.75 : 1;
        player.preservesPitch = true;
        player.onended = stop;
        player.onerror = () => {
          stop();
          setFailed(true);
        };
        setProgress(null);
        await player.play();
      } catch {
        if (!controller.signal.aborted) {
          stop();
          setFailed(true);
        }
      }
    },
    [available, src, slowSrc, speechText, variant, speaker, stop],
  );

  // Cancels both playback and pending synthesis when the source, question or accent changes.
  useEffect(() => stop, [src, slowSrc, speechText, variant, speaker, stop]);
  return { available, synthesized, mode, progress, failed, play, stop };
}
