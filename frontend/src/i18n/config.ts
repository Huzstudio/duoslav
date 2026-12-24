import type { Locale } from "@/lib/api/types";

export const LOCALES: Locale[] = ["tr", "ru"];
export const DEFAULT_LOCALE: Locale = "tr";
export const LOCALE_COOKIE = "lingo_locale";
export const THEME_COOKIE = "lingo_theme";

export const isLocale = (v: unknown): v is Locale => v === "tr" || v === "ru";

/** Picks tr/ru from an Accept-Language header; Turkish is the default. */
export function negotiateLocale(header: string | null | undefined): Locale {
  if (!header) return DEFAULT_LOCALE;
  for (const part of header.split(",")) {
    const tag = part.split(";")[0]!.trim().toLowerCase().slice(0, 2);
    if (isLocale(tag)) return tag;
  }
  return DEFAULT_LOCALE;
}

/** Domain defaults apply only before the visitor has picked a language. */
export function resolveLocale(stored: unknown, host: string | null, acceptLanguage: string | null): Locale {
  if (isLocale(stored)) return stored;
  const hostname = host?.split(":")[0]?.toLowerCase();
  if (hostname === "duoslav.ru" || hostname === "www.duoslav.ru") return "ru";
  if (hostname === "duoslav.com" || hostname === "www.duoslav.com") return "tr";
  return negotiateLocale(acceptLanguage);
}

export function format(template: string, vars: Record<string, string | number> = {}) {
  return template.replace(/\{(\w+)\}/g, (_, k: string) => (k in vars ? String(vars[k]) : `{${k}}`));
}

export function setCookie(name: string, value: string) {
  document.cookie = `${name}=${encodeURIComponent(value)}; Path=/; Max-Age=31536000; SameSite=Lax`;
}
