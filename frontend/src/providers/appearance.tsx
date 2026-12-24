"use client";

import { useEffect } from "react";
import { THEME_COOKIE, setCookie } from "@/i18n/config";
import type { ThemePreference } from "@/lib/api";
import { useSession } from "./session";

export function applyTheme(pref: ThemePreference) {
  const dark = pref === "dark" || (pref === "system" && window.matchMedia("(prefers-color-scheme: dark)").matches);
  document.documentElement.dataset.theme = dark ? "dark" : "light";
  setCookie(THEME_COOKIE, pref);
}

/** Inline script run before paint so the stored theme never flashes. */
export const themeBootScript = `(function(){try{var m=document.cookie.match(/(?:^|; )${THEME_COOKIE}=([^;]+)/);var p=m?decodeURIComponent(m[1]):"system";var d=p==="dark"||(p==="system"&&matchMedia("(prefers-color-scheme: dark)").matches);document.documentElement.dataset.theme=d?"dark":"light";}catch(e){}})();`;

/** Applies account preferences (theme, reduced motion) to the document and follows system theme changes. */
export function AppearanceSync() {
  const { user } = useSession();
  const theme = user?.preferences.theme;
  const reduce = user?.preferences.reduceMotion;
  useEffect(() => {
    if (!theme) return;
    applyTheme(theme);
    if (theme !== "system") return;
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    const onChange = () => applyTheme("system");
    mq.addEventListener("change", onChange);
    return () => mq.removeEventListener("change", onChange);
  }, [theme]);
  useEffect(() => {
    document.documentElement.dataset.motion = reduce ? "reduce" : "full";
  }, [reduce]);
  return null;
}
