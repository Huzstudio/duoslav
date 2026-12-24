import { render } from "@testing-library/react";
import type { ReactNode } from "react";
import { I18nProvider } from "@/i18n/provider";

export function renderWithI18n(ui: ReactNode, locale: "tr" | "ru" = "tr") {
  return render(<I18nProvider initialLocale={locale}>{ui}</I18nProvider>);
}
