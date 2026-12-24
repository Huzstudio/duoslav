"use client";

import { createContext, useCallback, useContext, useEffect, useState, type ReactNode } from "react";
import { useI18n } from "@/i18n/provider";
import type { Preferences, User } from "@/lib/api";
import { clearOffline } from "@/lib/offline";
import { useApi } from "./api";

type SessionState = {
  user: User | null;
  status: "loading" | "ready" | "error";
  error: unknown;
  setUser: (u: User | null) => void;
  refresh: () => Promise<void>;
  updatePreferences: (patch: Partial<Preferences>) => Promise<void>;
  signOut: () => Promise<void>;
};
const Ctx = createContext<SessionState | null>(null);

export function SessionProvider({ children }: { children: ReactNode }) {
  const api = useApi();
  const { locale, setLocale } = useI18n();
  const [user, setUserState] = useState<User | null>(null);
  const [status, setStatus] = useState<SessionState["status"]>("loading");
  const [error, setError] = useState<unknown>(null);

  const setUser = useCallback(
    (u: User | null) => {
      setUserState(u);
      if (u) {
        const owner = localStorage.getItem("lingo.offline.owner");
        if (owner && owner !== u.id) void clearOffline();
      }
      // Account preference wins over the device cookie once signed in (cross-device sync).
      if (u && u.preferences.interfaceLocale !== locale) setLocale(u.preferences.interfaceLocale);
    },
    [locale, setLocale],
  );

  const refresh = useCallback(async () => {
    try {
      setUser(await api.me());
      setStatus("ready");
    } catch (e) {
      setError(e);
      setStatus("error");
    }
  }, [api, setUser]);

  useEffect(() => {
    // Loads the session from the backend once the client exists.
    // eslint-disable-next-line react-hooks/set-state-in-effect
    void refresh();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [api]);

  const updatePreferences = useCallback(
    async (patch: Partial<Preferences>) => {
      if (patch.interfaceLocale) setLocale(patch.interfaceLocale);
      setUserState(await api.updatePreferences(patch));
    },
    [api, setLocale],
  );

  const signOut = useCallback(async () => {
    await api.logout();
    setUserState(null);
    await clearOffline();
  }, [api]);

  return <Ctx.Provider value={{ user, status, error, setUser, refresh, updatePreferences, signOut }}>{children}</Ctx.Provider>;
}

export function useSession() {
  const v = useContext(Ctx);
  if (!v) throw new Error("useSession must be used inside SessionProvider");
  return v;
}
