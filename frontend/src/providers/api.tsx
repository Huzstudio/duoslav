"use client";

import { createContext, useContext, useEffect, useRef, useState, type ReactNode } from "react";
import { useI18n } from "@/i18n/provider";
import { createApiClient, type ApiClient } from "@/lib/api";
import { Spinner } from "@/components/ui";

const Ctx = createContext<ApiClient | null>(null);

export function ApiProvider({ children }: { children: ReactNode }) {
  const { locale } = useI18n();
  const localeRef = useRef(locale);
  useEffect(() => {
    localeRef.current = locale;
  }, [locale]);
  const [client, setClient] = useState<ApiClient | null>(null);
  useEffect(() => {
    createApiClient(() => localeRef.current).then(setClient);
  }, []);
  if (!client)
    return (
      <div className="flex min-h-dvh items-center justify-center text-brand">
        <Spinner className="size-8" />
      </div>
    );
  return <Ctx.Provider value={client}>{children}</Ctx.Provider>;
}

export function useApi() {
  const c = useContext(Ctx);
  if (!c) throw new Error("useApi must be used inside ApiProvider");
  return c;
}
