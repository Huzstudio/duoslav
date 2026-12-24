"use client";

import { LoaderCircle, Square, Volume2 } from "lucide-react";
import { Button } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import { useSession } from "@/providers/session";
import type { Speaker } from "@/lib/tts/kokoro";
import { useAudioPlayback } from "./use-audio-playback";

/** On-demand local Kokoro speech for visible teaching text, vocabulary and feedback. */
export function SpeakButton({ text, className, speaker = "primary", label }: { text: string; className?: string; speaker?: Speaker; label?: string }) {
  const { m, f } = useI18n();
  const { user } = useSession();
  const { mode, progress, failed, play, stop } = useAudioPlayback(
    { src: null, slowSrc: null, speechText: text },
    user?.preferences?.englishVariant ?? "us",
    speaker,
  );
  if (!text.trim()) return null;
  return (
    <span className="inline-flex max-w-full flex-col items-start gap-1">
      <Button
        variant="ghost"
        size="icon"
        onClick={() => (mode ? stop() : void play(user?.preferences?.slowAudio ? "slow" : "normal"))}
        aria-label={mode ? m.audio.stop : (label ?? f(m.vocabulary.listen, { text }))}
        aria-pressed={Boolean(mode)}
        title={m.audio.kokoroVoice}
        className={className}
      >
        {progress ? (
          <LoaderCircle className="size-5 animate-spin motion-reduce:animate-none" aria-hidden />
        ) : mode ? (
          <Square className="size-5" aria-hidden />
        ) : (
          <Volume2 className="size-5" aria-hidden />
        )}
      </Button>
      {progress && (
        <span role="status" className="text-xs text-ink-muted">
          {progress.phase === "loading" ? m.audio.loading : m.audio.generating}
          {progress.percent === undefined ? "" : ` ${progress.percent}%`}
        </span>
      )}
      {failed && (
        <span role="alert" className="text-xs text-danger-ink dark:text-danger">
          {m.audio.failed}
        </span>
      )}
    </span>
  );
}
