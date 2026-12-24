"use client";

import { Languages } from "lucide-react";
import { useI18n } from "@/i18n/provider";
import { LOCALES } from "@/i18n/config";
import type { Locale } from "@/lib/api";
import { useSession } from "@/providers/session";

export function LocaleSwitch() {
  const { m, locale, setLocale } = useI18n();
  const { user, updatePreferences } = useSession();
  return (
    <label className="flex items-center gap-2 rounded-control border-2 border-line bg-surface px-2 text-sm font-semibold has-[:focus-visible]:outline-3 has-[:focus-visible]:outline-accent">
      <Languages className="size-4 text-ink-muted" aria-hidden />
      <span className="sr-only">{m.locale.label}</span>
      <select
        value={locale}
        onChange={(e) => {
          const l = e.target.value as Locale;
          if (user) void updatePreferences({ interfaceLocale: l });
          else setLocale(l);
        }}
        className="h-10 cursor-pointer bg-transparent pr-1 outline-none"
      >
        {LOCALES.map((l) => (
          <option key={l} value={l}>
            {m.locale[l]}
          </option>
        ))}
      </select>
    </label>
  );
}
