"use client";

import { createContext, useCallback, useContext, useMemo, useState, type ReactNode } from "react";
import type { Locale } from "@/lib/api/types";
import { format, LOCALE_COOKIE, setCookie } from "./config";
import ru from "./messages/ru";
import tr, { type Messages } from "./messages/tr";

const catalogs: Record<Locale, Messages> = { tr, ru };

type I18n = {
  locale: Locale;
  m: Messages;
  f: typeof format;
  setLocale: (l: Locale) => void;
  formatDate: (iso: string, opts?: Intl.DateTimeFormatOptions) => string;
};
const Ctx = createContext<I18n | null>(null);

export function I18nProvider({ initialLocale, children }: { initialLocale: Locale; children: ReactNode }) {
  const [locale, setLocaleState] = useState(initialLocale);
  const setLocale = useCallback((l: Locale) => {
    setCookie(LOCALE_COOKIE, l);
    document.documentElement.lang = l;
    setLocaleState(l);
  }, []);
  const value = useMemo<I18n>(
    () => ({
      locale,
      m: catalogs[locale],
      f: format,
      setLocale,
      formatDate: (iso, opts = { day: "numeric", month: "long", year: "numeric" }) =>
        new Intl.DateTimeFormat(locale === "ru" ? "ru-RU" : "tr-TR", opts).format(new Date(iso)),
    }),
    [locale, setLocale],
  );
  return <Ctx.Provider value={value}>{children}</Ctx.Provider>;
}

export function useI18n() {
  const v = useContext(Ctx);
  if (!v) throw new Error("useI18n must be used inside I18nProvider");
  return v;
}

export { catalogs };
