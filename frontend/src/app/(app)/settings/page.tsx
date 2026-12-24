"use client";

import { useState } from "react";
import { Alert, Card, CardTitle, errorMessage, SectionHeading, Segmented, Switch } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import type { DailyGoalXp, Locale, Preferences, StudyMinutes, ThemePreference } from "@/lib/api";
import { useApi } from "@/providers/api";
import { useSession } from "@/providers/session";

export default function SettingsPage() {
  const { m, f, locale } = useI18n();
  const api = useApi();
  const { user, updatePreferences } = useSession();
  const [error, setError] = useState<unknown>(null);
  const [saved, setSaved] = useState(false);
  if (!user) return null;
  const p = user.preferences;
  const deviceOnly = api.mode === "fixtures";

  const save = async (patch: Partial<Preferences>) => {
    setError(null);
    setSaved(false);
    try {
      await updatePreferences(patch);
      setSaved(true);
    } catch (e) {
      setError(e);
    }
  };
  const zones = Array.from(new Set([p.timezone, "Europe/Istanbul", "Europe/Moscow", Intl.DateTimeFormat().resolvedOptions().timeZone]));

  return (
    <div className="flex flex-col gap-6">
      <SectionHeading title={m.settings.title} />
      <p className="sr-only" aria-live="polite">
        {saved ? m.common.saved : ""}
      </p>
      {error != null && (
        <Alert tone="danger" live>
          {errorMessage(error, m)}
        </Alert>
      )}

      <Card className="flex flex-col gap-5">
        <CardTitle>{m.settings.learning}</CardTitle>
        <Segmented<Locale>
          label={m.settings.language}
          value={p.interfaceLocale}
          onChange={(v) => save({ interfaceLocale: v })}
          options={[
            { value: "tr", label: m.locale.tr },
            { value: "ru", label: m.locale.ru },
          ]}
        />
        <p className="-mt-3 text-sm text-ink-muted">{m.settings.languageSub}</p>
        <Segmented<"us" | "uk">
          label={m.settings.variant}
          value={p.englishVariant}
          onChange={(v) => save({ englishVariant: v })}
          options={[
            { value: "us", label: m.onboarding.us },
            { value: "uk", label: m.onboarding.uk },
          ]}
        />
        <Segmented<`${DailyGoalXp}`>
          label={m.settings.dailyGoal}
          value={`${p.dailyGoalXp}`}
          onChange={(v) => save({ dailyGoalXp: Number(v) as DailyGoalXp })}
          options={(["20", "30", "50"] as const).map((v) => ({ value: v, label: f(m.common.xp, { n: v }) }))}
        />
        <Segmented<`${StudyMinutes}`>
          label={m.settings.studyTime}
          value={`${p.studyMinutes}`}
          onChange={(v) => save({ studyMinutes: Number(v) as StudyMinutes })}
          options={(["5", "10", "15", "20", "30", "60"] as const).map((v) => ({ value: v, label: f(m.common.minutes, { n: v }) }))}
        />
        <label className="flex flex-col gap-1.5">
          <span className="font-semibold">{m.settings.timezone}</span>
          <select className="h-12 rounded-control border-2 border-line bg-surface px-3" value={p.timezone} onChange={(e) => save({ timezone: e.target.value })}>
            {zones.map((z) => (
              <option key={z} value={z}>
                {z}
              </option>
            ))}
          </select>
          <span className="text-sm text-ink-muted">{m.settings.timezoneSub}</span>
        </label>
      </Card>

      <Card className="flex flex-col gap-2">
        <CardTitle>{m.settings.appearance}</CardTitle>
        <Segmented<ThemePreference>
          label={m.settings.theme}
          value={p.theme}
          onChange={(v) => save({ theme: v })}
          options={(["system", "light", "dark"] as const).map((v) => ({ value: v, label: m.settings.themes[v] }))}
        />
        {deviceOnly && <p className="text-sm text-ink-subtle">{m.settings.deviceOnly}</p>}
      </Card>

      <Card className="flex flex-col divide-y divide-line">
        <CardTitle className="pb-2">{m.settings.accessibility}</CardTitle>
        <Switch checked={p.soundEffects} onChange={(v) => save({ soundEffects: v })} label={m.settings.sound} />
        <Switch checked={p.slowAudio} onChange={(v) => save({ slowAudio: v })} label={m.settings.slowAudio} />
        <Switch checked={p.reduceMotion} onChange={(v) => save({ reduceMotion: v })} label={m.settings.reduceMotion} />
        <Switch checked={p.reminders} onChange={(v) => save({ reminders: v })} label={m.settings.reminders} description={m.settings.remindersSub} />
        {deviceOnly && <p className="pt-3 text-sm text-ink-subtle">{m.settings.deviceOnly}</p>}
      </Card>
      <a href="/audio-notices.txt" target="_blank" rel="noopener noreferrer" className="text-sm font-semibold text-brand-strong underline">
        {locale === "ru" ? "Источники и лицензии речевых моделей" : "Ses modelleri, kaynaklar ve lisanslar"}
      </a>
    </div>
  );
}
