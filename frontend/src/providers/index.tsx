"use client";

import type { ReactNode } from "react";
import { I18nProvider } from "@/i18n/provider";
import type { Locale } from "@/lib/api";
import { ApiProvider } from "./api";
import { AppearanceSync } from "./appearance";
import { ConnectionBanner } from "./connection";
import { DevFixtureBanner } from "./dev-banner";
import { OfflineSupport } from "./offline";
import { SessionProvider } from "./session";

export function Providers({ locale, children }: { locale: Locale; children: ReactNode }) {
  return (
    <I18nProvider initialLocale={locale}>
      <ApiProvider>
        <SessionProvider>
          <OfflineSupport />
          <DevFixtureBanner />
          <AppearanceSync />
          <ConnectionBanner />
          {children}
        </SessionProvider>
      </ApiProvider>
    </I18nProvider>
  );
}
