"use client";

import { Snail, Square, Volume2 } from "lucide-react";
import { Button, Segmented } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import { useSession } from "@/providers/session";
import type { Locale, StudyItem } from "@/lib/api";
import { useAudioPlayback } from "./use-audio-playback";

export type StudyLanguage = Locale | "both";
const names = { tr: "Türkçe", ru: "Русский" };

export function StudyLanguagePicker({ value, onChange }: { value: StudyLanguage; onChange: (value: StudyLanguage) => void }) {
  const { m } = useI18n();
  return (
    <Segmented
      label={m.study.language}
      value={value}
      onChange={onChange}
      options={[
        { value: "tr", label: names.tr },
        { value: "ru", label: names.ru },
        { value: "both", label: m.study.both },
      ]}
    />
  );
}

function Translation({ item, language }: { item: StudyItem; language: Locale }) {
  const { m, f } = useI18n();
  const { user } = useSession();
  const translation = item.translations[language];
  const audio = translation.audio;
  // Native text is never passed to the English Kokoro model or to a browser fallback.
  const { mode, failed, play, stop } = useAudioPlayback({ src: audio?.url ?? null, slowSrc: audio?.slow_url ?? null }, "us");
  return (
    <div className="flex min-w-0 flex-col gap-1 rounded-control bg-surface-sunken px-3 py-2">
      <p className="text-xs font-bold text-ink-subtle" lang={language}>
        {names[language]}
      </p>
      {translation.text ? (
        <p className="text-sm leading-relaxed break-words" lang={language}>
          {translation.text}
        </p>
      ) : (
        <p className="text-sm text-ink-muted">{m.study.missing}</p>
      )}
      {translation.text &&
        (audio ? (
          <div className="flex items-center gap-1">
            <Button
              variant="ghost"
              size="icon"
              aria-label={mode ? m.audio.stop : f(m.study.listen, { language: names[language] })}
              aria-pressed={Boolean(mode)}
              onClick={() => (mode ? stop() : void play(user?.preferences?.slowAudio ? "slow" : "normal"))}
            >
              {mode ? <Square className="size-4" aria-hidden /> : <Volume2 className="size-4" aria-hidden />}
            </Button>
            <Button
              variant="ghost"
              size="icon"
              aria-label={mode === "slow" ? m.audio.stop : f(m.study.slow, { language: names[language] })}
              aria-pressed={mode === "slow"}
              onClick={() => (mode === "slow" ? stop() : void play("slow"))}
            >
              <Snail className="size-4" aria-hidden />
            </Button>
            <span className="text-xs text-ink-subtle">{m.study.piper}</span>
          </div>
        ) : (
          <p className="text-xs text-ink-subtle">{m.study.audioMissing}</p>
        ))}
      {mode && (
        <span role="status" className="sr-only">
          {m.audio.playing}
        </span>
      )}
      {failed && (
        <p role="alert" className="text-xs text-danger-ink dark:text-danger">
          {m.audio.failed}
        </p>
      )}
    </div>
  );
}

export function StudyTranslations({ item, language }: { item?: StudyItem; language: StudyLanguage }) {
  const { locale } = useI18n();
  if (!item) return null;
  const languages: Locale[] = language === "both" ? ["tr", "ru"] : [language];
  return (
    <div className="mt-2 grid gap-2 not-italic" lang={locale}>
      {languages.map((lang) => (
        <Translation key={lang} item={item} language={lang} />
      ))}
    </div>
  );
}
