"use client";

import { LoaderCircle, Snail, Square, Volume2 } from "lucide-react";
import { useEffect, useRef } from "react";
import { Button } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import type { AudioSource, EnglishVariant } from "@/lib/api";
import { cn } from "@/lib/cn";
import { isKokoroReady } from "@/lib/tts/kokoro";
import { useAudioPlayback } from "./use-audio-playback";

/** Ready course recordings with one shared playback owner across the app. */
export function AudioControls({
  audio,
  variant,
  slowDefault,
  autoPlay,
  compact,
}: {
  audio: AudioSource;
  variant: EnglishVariant;
  slowDefault?: boolean;
  autoPlay?: boolean;
  compact?: boolean;
}) {
  const { m } = useI18n();
  const { available, synthesized, mode, progress, failed, play, stop } = useAudioPlayback(audio, variant);
  const autoTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const cancelAuto = () => {
    if (autoTimer.current !== null) {
      clearTimeout(autoTimer.current);
      autoTimer.current = null;
    }
  };
  useEffect(() => {
    // Retain the initial user gesture before automatic playback.
    if (autoPlay && available && (!synthesized || isKokoroReady())) {
      const timer = setTimeout(() => {
        autoTimer.current = null;
        void play(slowDefault ? "slow" : "normal");
      }, 250);
      autoTimer.current = timer;
      return () => {
        clearTimeout(timer);
        if (autoTimer.current === timer) autoTimer.current = null;
      };
    }
  }, [autoPlay, available, synthesized, play, slowDefault]);
  if (!available) return <p className="text-sm text-ink-muted">{m.audio.unavailable}</p>;
  const status = progress
    ? progress.phase === "loading"
      ? `${m.audio.loading}${progress.percent === undefined ? "" : ` ${progress.percent}%`}`
      : m.audio.generating
    : mode
      ? m.audio.playing
      : "";
  return (
    <div className="flex flex-col items-center gap-2">
      <div className={cn("flex items-center gap-3", compact && "gap-2")}>
        <button
          type="button"
          onClick={() => {
            cancelAuto();
            if (mode === "normal") stop();
            else void play("normal");
          }}
          aria-label={mode === "normal" ? m.audio.stop : m.audio.play}
          aria-pressed={mode === "normal"}
          className={cn(
            "flex items-center justify-center rounded-card bg-accent text-ink-inverse shadow-[0_4px_0_var(--info-ink)] transition-transform active:translate-y-[2px] active:shadow-none dark:text-[#0b1226]",
            compact ? "size-12" : "size-20",
          )}
        >
          {mode === "normal" ? (
            progress ? (
              <LoaderCircle className="size-7 animate-spin motion-reduce:animate-none" aria-hidden />
            ) : (
              <Square className={compact ? "size-5" : "size-8"} aria-hidden />
            )
          ) : (
            <Volume2 className={compact ? "size-6" : "size-10"} aria-hidden />
          )}
        </button>
        <Button
          variant="secondary"
          size={compact ? "icon" : "md"}
          onClick={() => {
            cancelAuto();
            if (mode === "slow") stop();
            else void play("slow");
          }}
          aria-label={mode === "slow" ? m.audio.stop : m.audio.slow}
          aria-pressed={mode === "slow"}
        >
          {mode === "slow" ? (
            progress ? (
              <LoaderCircle className="size-5 animate-spin motion-reduce:animate-none" aria-hidden />
            ) : (
              <Square className="size-5" aria-hidden />
            )
          ) : (
            <Snail className="size-5" aria-hidden />
          )}
          {!compact && <span>{m.audio.slow}</span>}
        </Button>
      </div>
      <p className={progress ? "text-center text-sm text-ink-muted" : "sr-only"} role="status">
        {status}
      </p>
      {failed && (
        <p role="alert" className="max-w-sm text-center text-sm text-danger-ink dark:text-danger">
          {m.audio.failed}
        </p>
      )}
      {synthesized && !compact && (
        <p className="max-w-sm text-center text-xs text-ink-muted">
          {m.audio.kokoroVoice} · {variant === "uk" ? m.audio.british : m.audio.american}
        </p>
      )}
    </div>
  );
}
